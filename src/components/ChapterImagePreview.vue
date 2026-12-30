<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { useStore } from '../store.ts'
import { commands } from '../bindings.ts'
import type { ChapterInfo, Comic } from '../bindings.ts'
import {
  PhArrowClockwise,
  PhArrowLeft,
  PhArrowsOut,
  PhCaretLeft,
  PhCaretRight,
  PhDownloadSimple,
  PhFolderOpen,
  PhImage,
  PhMinus,
  PhPlus,
  PhSidebarSimple,
  PhSlidersHorizontal,
  PhWarningCircle,
  PhX,
} from '@phosphor-icons/vue'

type PreviewSource = 'Local' | 'Online'
type FitMode = 'fit' | 'width' | 'original' | 'manual'

type ChapterPreview = {
  chapterId: number
  chapterTitle: string
  source: PreviewSource
  images: { index: number; name: string }[]
}

type ChapterPreviewImageData = {
  name: string
  mime: string
  data: number[]
  source: PreviewSource
}

type CommandResult<T> = { status: 'ok'; data: T } | { status: 'error'; error: { message: string } }

type PreviewCommands = {
  getChapterPreview: (comic: Comic, chapterId: number) => Promise<CommandResult<ChapterPreview>>
  getChapterPreviewImage: (
    comic: Comic,
    chapterId: number,
    imageIndex: number,
    source: PreviewSource,
  ) => Promise<CommandResult<ChapterPreviewImageData>>
}

type LoadedImage = {
  cacheKey: string
  position: number
  index: number
  url: string
  name: string
  mime: string
  source: PreviewSource
  byteLength: number
}

const props = defineProps<{
  comic: Comic
  chapter: ChapterInfo
}>()

const emit = defineEmits<{
  close: []
}>()

const store = useStore()
const previewCommands = commands as unknown as PreviewCommands

const rootRef = ref<HTMLElement | null>(null)
const viewportRef = ref<HTMLElement | null>(null)
const preview = ref<ChapterPreview | null>(null)
const metadataLoading = ref(false)
const overallError = ref('')
const currentPosition = ref(0)
const currentEntry = ref<LoadedImage | null>(null)
const currentImageLoading = ref(false)
const currentImageError = ref('')
const naturalSize = ref({ width: 0, height: 0 })
const pageInput = ref('1')
const fitMode = ref<FitMode>('fit')
const manualZoom = ref(1)
const viewportSize = ref({ width: 0, height: 0 })
const pan = ref({ x: 0, y: 0 })
const panning = ref(false)
const preloadEnabled = ref(true)
const showThumbnails = ref(true)
const showSettings = ref(true)
const compactLayout = ref(false)
const compactThumbsOpen = ref(false)
const compactSettingsOpen = ref(false)
const isFullscreen = ref(false)
const feedback = ref('')
const feedbackIsError = ref(false)
const downloading = ref(false)
const thumbnailVersion = ref(0)
const thumbnailErrors = ref<Set<number>>(new Set())

const mainCache = new Map<string, LoadedImage>()
const mainPending = new Map<string, Promise<LoadedImage>>()
const thumbnailCache = new Map<string, string>()
const thumbnailPending = new Map<string, Promise<void>>()
const thumbnailElements = new Map<number, HTMLElement>()

let chapterGeneration = 0
let pageRequestId = 0
let preloadTimer: ReturnType<typeof setTimeout> | undefined
let feedbackTimer: ReturnType<typeof setTimeout> | undefined
let thumbnailObserver: IntersectionObserver | undefined
let viewportObserver: ResizeObserver | undefined
let compactMedia: MediaQueryList | undefined
let previousFocus: HTMLElement | null = null
let panOrigin = { pointerX: 0, pointerY: 0, x: 0, y: 0 }

const totalPages = computed(() => preview.value?.images.length ?? 0)
const currentImage = computed(() => preview.value?.images[currentPosition.value])
const currentPage = computed(() => currentPosition.value + 1)
const currentSource = computed<PreviewSource>(() => currentEntry.value?.source ?? preview.value?.source ?? 'Online')
const sourceText = computed(() => (currentSource.value === 'Local' ? '本地图片' : '在线图片'))
const isDownloaded = computed(() => props.chapter.isDownloaded === true)
const downloadTaskActive = computed(() => {
  const state = store.progresses.get(props.chapter.chapterId)?.state
  return state === 'Pending' || state === 'Downloading' || state === 'Paused'
})
const showLocalFallbackNotice = computed(
  () => preview.value !== null && !metadataLoading.value && isDownloaded.value && currentSource.value === 'Online',
)
const thumbnailsVisible = computed(() => (compactLayout.value ? compactThumbsOpen.value : showThumbnails.value))
const settingsVisible = computed(() => (compactLayout.value ? compactSettingsOpen.value : showSettings.value))

const actualZoom = computed(() => {
  if (fitMode.value === 'manual') {
    return manualZoom.value
  }
  if (fitMode.value === 'original') {
    return 1
  }

  const { width: imageWidth, height: imageHeight } = naturalSize.value
  if (imageWidth === 0 || imageHeight === 0) {
    return 1
  }

  const availableWidth = Math.max(1, viewportSize.value.width - 48)
  const availableHeight = Math.max(1, viewportSize.value.height - 48)
  const widthScale = availableWidth / imageWidth
  if (fitMode.value === 'width') {
    return Math.max(0.01, widthScale)
  }
  return Math.max(0.01, Math.min(widthScale, availableHeight / imageHeight))
})

const zoomPercent = computed(() => Math.round(actualZoom.value * 100))
const displayedImageSize = computed(() => ({
  width: Math.max(1, Math.round(naturalSize.value.width * actualZoom.value)),
  height: Math.max(1, Math.round(naturalSize.value.height * actualZoom.value)),
}))
const canPan = computed(
  () =>
    currentEntry.value !== null &&
    (displayedImageSize.value.width > viewportSize.value.width - 24 ||
      displayedImageSize.value.height > viewportSize.value.height - 24),
)
const pageStageStyle = computed(() => ({
  width: `${Math.max(viewportSize.value.width, displayedImageSize.value.width + 48)}px`,
  height: `${Math.max(viewportSize.value.height, displayedImageSize.value.height + 48)}px`,
}))
const imageFrameStyle = computed(() => ({
  width: `${displayedImageSize.value.width}px`,
  height: `${displayedImageSize.value.height}px`,
  transform: `translate(${pan.value.x}px, ${pan.value.y}px)`,
}))

class StalePreviewRequest extends Error {}

function errorMessage(error: unknown) {
  if (error instanceof Error) {
    return error.message
  }
  if (typeof error === 'object' && error !== null && 'message' in error) {
    return String(error.message)
  }
  return String(error)
}

function setFeedback(text: string, isError = false) {
  feedback.value = text
  feedbackIsError.value = isError
  if (feedbackTimer !== undefined) {
    clearTimeout(feedbackTimer)
  }
  feedbackTimer = setTimeout(() => {
    feedback.value = ''
  }, 4000)
}

function makeObjectUrl(data: ChapterPreviewImageData) {
  const bytes = new Uint8Array(data.data)
  return URL.createObjectURL(new Blob([bytes], { type: data.mime || 'application/octet-stream' }))
}

function shouldRetainMainImage(position: number, generation: number) {
  if (generation !== chapterGeneration) {
    return false
  }
  if (!preloadEnabled.value) {
    return position === currentPosition.value
  }
  return Math.abs(position - currentPosition.value) <= 2
}

function pruneMainCache() {
  for (const [key, entry] of mainCache) {
    if (!shouldRetainMainImage(entry.position, chapterGeneration)) {
      URL.revokeObjectURL(entry.url)
      mainCache.delete(key)
    }
  }
}

async function getMainImage(position: number, generation: number): Promise<LoadedImage> {
  const chapterPreview = preview.value
  const image = chapterPreview?.images[position]
  if (chapterPreview === undefined || chapterPreview === null || image === undefined) {
    throw new StalePreviewRequest()
  }

  const source = chapterPreview.source
  const cacheKey = `${image.index}:${source}`
  const cached = mainCache.get(cacheKey)
  if (cached !== undefined) {
    return cached
  }

  const pending = mainPending.get(cacheKey)
  if (pending !== undefined) {
    return pending
  }

  const request = (async () => {
    if (typeof previewCommands.getChapterPreviewImage !== 'function') {
      throw new Error('章节图片预览命令尚未集成，请等待后端绑定更新')
    }
    const result = await previewCommands.getChapterPreviewImage(props.comic, props.chapter.chapterId, image.index, source)
    if (result.status === 'error') {
      throw new Error(result.error.message)
    }
    if (generation !== chapterGeneration) {
      throw new StalePreviewRequest()
    }

    const url = makeObjectUrl(result.data)
    const entry: LoadedImage = {
      cacheKey,
      position,
      index: image.index,
      url,
      name: result.data.name,
      mime: result.data.mime,
      source: result.data.source,
      byteLength: result.data.data.length,
    }
    const sourceChangedWhileLoading = preview.value?.source !== source
    if (!shouldRetainMainImage(position, generation) || sourceChangedWhileLoading) {
      URL.revokeObjectURL(url)
      throw new StalePreviewRequest()
    }
    mainCache.set(cacheKey, entry)
    return entry
  })()

  mainPending.set(cacheKey, request)
  try {
    return await request
  } finally {
    if (mainPending.get(cacheKey) === request) {
      mainPending.delete(cacheKey)
    }
  }
}

async function loadCurrentImage() {
  if (totalPages.value === 0) {
    return
  }

  const requestId = ++pageRequestId
  const generation = chapterGeneration
  const position = currentPosition.value
  currentImageLoading.value = true
  currentImageError.value = ''
  currentEntry.value = null
  naturalSize.value = { width: 0, height: 0 }
  resetPanAndScroll()
  pruneMainCache()

  try {
    const entry = await getMainImage(position, generation)
    if (requestId !== pageRequestId || generation !== chapterGeneration || position !== currentPosition.value) {
      return
    }
    currentEntry.value = entry
    await nextTick()
    if (requestId === pageRequestId && generation === chapterGeneration) {
      schedulePreloads()
    }
  } catch (error) {
    if (error instanceof StalePreviewRequest || requestId !== pageRequestId || generation !== chapterGeneration) {
      return
    }
    const shouldFallbackToOnline = preview.value?.source === 'Local'
    if (shouldFallbackToOnline && preview.value !== null) {
      preview.value.source = 'Online'
      clearMainCache()
      setFeedback('本地图片读取失败，已切换在线预览', true)
      void loadCurrentImage()
      return
    }
    currentImageLoading.value = false
    currentImageError.value = errorMessage(error)
  }
}

function schedulePreloads() {
  if (preloadTimer !== undefined) {
    clearTimeout(preloadTimer)
  }
  if (!preloadEnabled.value || preview.value === null) {
    return
  }

  const generation = chapterGeneration
  const position = currentPosition.value
  preloadTimer = setTimeout(() => {
    if (generation !== chapterGeneration || position !== currentPosition.value) {
      return
    }
    for (const nextPosition of [position - 1, position + 1, position - 2, position + 2]) {
      if (nextPosition < 0 || nextPosition >= totalPages.value) {
        continue
      }
      void getMainImage(nextPosition, generation).catch(() => undefined)
    }
  }, 80)
}

function goToPage(page: number) {
  if (totalPages.value === 0) {
    return
  }
  const nextPosition = Math.min(totalPages.value - 1, Math.max(0, Math.trunc(page) - 1))
  if (nextPosition === currentPosition.value) {
    pageInput.value = String(currentPage.value)
    return
  }
  currentPosition.value = nextPosition
  pageInput.value = String(nextPosition + 1)
  void loadCurrentImage()
  void nextTick(() => scrollCurrentThumbnailIntoView())
}

function commitPageInput() {
  const page = Number(pageInput.value)
  if (!Number.isInteger(page) || page < 1 || page > totalPages.value) {
    pageInput.value = String(currentPage.value)
    setFeedback(`请输入 1 到 ${totalPages.value} 之间的页码`, true)
    return
  }
  goToPage(page)
}

function scrollCurrentThumbnailIntoView() {
  const index = currentImage.value?.index
  if (index === undefined) {
    return
  }
  thumbnailElements.get(index)?.scrollIntoView({ block: 'nearest', behavior: 'smooth' })
}

function resetPanAndScroll() {
  pan.value = { x: 0, y: 0 }
  if (viewportRef.value !== null) {
    viewportRef.value.scrollTo({ left: 0, top: 0 })
  }
}

function setFitMode(mode: Exclude<FitMode, 'manual'>) {
  fitMode.value = mode
  resetPanAndScroll()
}

function setManualZoom(value: number) {
  const viewport = viewportRef.value
  const previousZoom = actualZoom.value
  const nextZoom = Math.min(4, Math.max(0.25, value))
  const centerX = viewport === null ? 0 : (viewport.scrollLeft + viewport.clientWidth / 2) / previousZoom
  const centerY = viewport === null ? 0 : (viewport.scrollTop + viewport.clientHeight / 2) / previousZoom

  fitMode.value = 'manual'
  manualZoom.value = nextZoom
  void nextTick(() => {
    if (viewport !== null) {
      viewport.scrollLeft = centerX * nextZoom - viewport.clientWidth / 2
      viewport.scrollTop = centerY * nextZoom - viewport.clientHeight / 2
    }
  })
}

function zoomIn() {
  setManualZoom(actualZoom.value + 0.1)
}

function zoomOut() {
  setManualZoom(actualZoom.value - 0.1)
}

function handleZoomInput(event: Event) {
  setManualZoom(Number((event.target as HTMLInputElement).value) / 100)
}

function handleFitSelection(event: Event) {
  const mode = (event.target as HTMLSelectElement).value
  if (mode === 'fit' || mode === 'width' || mode === 'original') {
    setFitMode(mode)
  }
}

function handleWheel(event: WheelEvent) {
  if (!event.ctrlKey || currentEntry.value === null) {
    return
  }
  setManualZoom(actualZoom.value * (event.deltaY < 0 ? 1.1 : 1 / 1.1))
}

function toggleDoubleClickZoom() {
  if (fitMode.value === 'fit') {
    setFitMode('original')
  } else {
    setFitMode('fit')
  }
}

function startPan(event: PointerEvent) {
  if (!canPan.value || event.button !== 0) {
    return
  }
  event.preventDefault()
  const target = event.currentTarget as HTMLElement
  target.setPointerCapture(event.pointerId)
  panning.value = true
  panOrigin = { pointerX: event.clientX, pointerY: event.clientY, x: pan.value.x, y: pan.value.y }
}

function movePan(event: PointerEvent) {
  if (!panning.value) {
    return
  }
  pan.value = {
    x: panOrigin.x + event.clientX - panOrigin.pointerX,
    y: panOrigin.y + event.clientY - panOrigin.pointerY,
  }
}

function stopPan(event: PointerEvent) {
  if (!panning.value) {
    return
  }
  panning.value = false
  const target = event.currentTarget as HTMLElement
  if (target.hasPointerCapture(event.pointerId)) {
    target.releasePointerCapture(event.pointerId)
  }
}

function handleCurrentImageLoad(event: Event) {
  const image = event.target as HTMLImageElement
  const entry = currentEntry.value
  if (entry === null || image.src !== entry.url) {
    return
  }
  naturalSize.value = { width: image.naturalWidth, height: image.naturalHeight }
  currentImageLoading.value = false
  currentImageError.value = ''
}

function handleCurrentImageError(event: Event) {
  const image = event.target as HTMLImageElement
  const entry = currentEntry.value
  if (entry === null || image.src !== entry.url) {
    return
  }
  URL.revokeObjectURL(entry.url)
  mainCache.delete(entry.cacheKey)
  currentEntry.value = null

  // 本地文件可能已损坏或内容被替换；读取成功不代表浏览器能够解码，统一回退在线来源
  if (preview.value?.source === 'Local') {
    preview.value.source = 'Online'
    clearMainCache()
    for (const url of thumbnailCache.values()) {
      URL.revokeObjectURL(url)
    }
    thumbnailCache.clear()
    thumbnailErrors.value = new Set()
    thumbnailVersion.value += 1
    setFeedback('本地图片无法解码，已切换在线预览', true)
    void loadCurrentImage()
    return
  }

  currentImageLoading.value = false
  currentImageError.value = '图片数据已获取，但无法解码显示。请重试当前页。'
}

function retryCurrentImage() {
  const entry = currentEntry.value
  if (entry !== null) {
    URL.revokeObjectURL(entry.url)
    mainCache.delete(entry.cacheKey)
    currentEntry.value = null
  }
  void loadCurrentImage()
}

function thumbnailKey(index: number) {
  return `${index}:${preview.value?.source ?? 'Online'}`
}

function getThumbnailUrl(index: number) {
  void thumbnailVersion.value
  const key = thumbnailKey(index)
  const url = thumbnailCache.get(key)
  if (url !== undefined) {
    thumbnailCache.delete(key)
    thumbnailCache.set(key, url)
  }
  return url
}

async function loadThumbnail(index: number) {
  const chapterPreview = preview.value
  if (chapterPreview === null) {
    return
  }
  const key = thumbnailKey(index)
  if (thumbnailCache.has(key) || thumbnailPending.has(key)) {
    return
  }

  const generation = chapterGeneration
  const source = chapterPreview.source
  const request = (async () => {
    try {
      if (typeof previewCommands.getChapterPreviewImage !== 'function') {
        return
      }
      const result = await previewCommands.getChapterPreviewImage(props.comic, props.chapter.chapterId, index, source)
      if (result.status === 'error') {
        throw new Error(result.error.message)
      }
      const url = makeObjectUrl(result.data)
      if (generation !== chapterGeneration || preview.value?.source !== source) {
        URL.revokeObjectURL(url)
        return
      }
      thumbnailCache.set(key, url)
      while (thumbnailCache.size > 8) {
        const oldestKey = thumbnailCache.keys().next().value
        if (oldestKey === undefined) {
          break
        }
        const oldestUrl = thumbnailCache.get(oldestKey)
        if (oldestUrl !== undefined) {
          URL.revokeObjectURL(oldestUrl)
        }
        thumbnailCache.delete(oldestKey)
      }
      thumbnailErrors.value.delete(index)
      thumbnailVersion.value += 1
    } catch {
      if (generation === chapterGeneration) {
        thumbnailErrors.value = new Set(thumbnailErrors.value).add(index)
      }
    }
  })()

  thumbnailPending.set(key, request)
  try {
    await request
  } finally {
    if (thumbnailPending.get(key) === request) {
      thumbnailPending.delete(key)
    }
  }
}

function setThumbnailRef(index: number, element: unknown) {
  const previous = thumbnailElements.get(index)
  if (previous !== undefined && previous !== element) {
    thumbnailObserver?.unobserve(previous)
    thumbnailElements.delete(index)
  }
  if (element instanceof HTMLElement) {
    thumbnailElements.set(index, element)
    if (thumbnailObserver !== undefined) {
      thumbnailObserver.observe(element)
    } else {
      void loadThumbnail(index)
    }
  }
}

function toggleThumbnails() {
  if (compactLayout.value) {
    compactThumbsOpen.value = !compactThumbsOpen.value
    compactSettingsOpen.value = false
  } else {
    showThumbnails.value = !showThumbnails.value
  }
}

function toggleSettings() {
  if (compactLayout.value) {
    compactSettingsOpen.value = !compactSettingsOpen.value
    compactThumbsOpen.value = false
  } else {
    showSettings.value = !showSettings.value
  }
}

function updateViewportSize() {
  const viewport = viewportRef.value
  if (viewport !== null) {
    viewportSize.value = { width: viewport.clientWidth, height: viewport.clientHeight }
  }
}

function handleCompactChange() {
  compactLayout.value = compactMedia?.matches ?? false
  compactThumbsOpen.value = false
  compactSettingsOpen.value = false
  void nextTick(updateViewportSize)
}

function handleFullscreenChange() {
  isFullscreen.value = document.fullscreenElement === rootRef.value
}

async function toggleFullscreen() {
  try {
    if (document.fullscreenElement !== null) {
      await document.exitFullscreen()
      return
    }
    if (rootRef.value?.requestFullscreen === undefined) {
      setFeedback('当前环境不支持浏览器全屏 API', true)
      return
    }
    await rootRef.value.requestFullscreen()
  } catch (error) {
    setFeedback(`全屏操作失败：${errorMessage(error)}`, true)
  }
}

async function closePreview() {
  if (document.fullscreenElement !== null) {
    try {
      await document.exitFullscreen()
    } catch (error) {
      setFeedback(`退出全屏失败：${errorMessage(error)}`, true)
      return
    }
  }
  releaseResources()
  emit('close')
}

function handleKeydown(event: KeyboardEvent) {
  const target = event.target
  if (event.key === 'Escape') {
    event.preventDefault()
    if (document.fullscreenElement !== null) {
      void toggleFullscreen()
    } else {
      void closePreview()
    }
    return
  }
  if (
    target instanceof HTMLElement &&
    (target.matches('input, textarea, select') || target.isContentEditable)
  ) {
    return
  }
  if (event.altKey || event.metaKey) {
    return
  }

  switch (event.key) {
    case 'ArrowLeft':
    case 'PageUp':
      event.preventDefault()
      goToPage(currentPage.value - 1)
      break
    case 'ArrowRight':
    case 'PageDown':
      event.preventDefault()
      goToPage(currentPage.value + 1)
      break
    case 'Home':
      event.preventDefault()
      goToPage(1)
      break
    case 'End':
      event.preventDefault()
      goToPage(totalPages.value)
      break
    case '+':
    case '=':
      event.preventDefault()
      zoomIn()
      break
    case '-':
      event.preventDefault()
      zoomOut()
      break
    case '0':
      event.preventDefault()
      setFitMode('fit')
      break
  }
}

async function openChapterDirectory() {
  const path = props.chapter.chapterDownloadDir
  if (path === undefined || path === null || path === '') {
    setFeedback('本话没有可用的本地目录', true)
    return
  }
  try {
    const result = await commands.showPathInFileManager(path)
    if (result.status === 'error') {
      setFeedback(`打开目录失败：${result.error.message}`, true)
    }
  } catch (error) {
    setFeedback(`打开目录失败：${errorMessage(error)}`, true)
  }
}

async function downloadCurrentChapter() {
  if (downloading.value || downloadTaskActive.value || isDownloaded.value) {
    return
  }
  downloading.value = true
  try {
    const result = await commands.createDownloadTask(props.comic, props.chapter.chapterId)
    if (result.status === 'error') {
      setFeedback(`创建下载任务失败：${result.error.message}`, true)
      return
    }
    setFeedback('已创建本话下载任务，预览和其他任务不受影响')
  } catch (error) {
    setFeedback(`创建下载任务失败：${errorMessage(error)}`, true)
  } finally {
    downloading.value = false
  }
}

function formatBytes(bytes: number) {
  if (bytes < 1024) {
    return `${bytes} B`
  }
  if (bytes < 1024 * 1024) {
    return `${(bytes / 1024).toFixed(1)} KB`
  }
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`
}

function formatMime(mime: string) {
  return mime.split('/').pop()?.toUpperCase() || 'UNKNOWN'
}

function clearMainCache() {
  for (const entry of mainCache.values()) {
    URL.revokeObjectURL(entry.url)
  }
  mainCache.clear()
}

function releaseResources() {
  chapterGeneration += 1
  pageRequestId += 1
  if (preloadTimer !== undefined) {
    clearTimeout(preloadTimer)
    preloadTimer = undefined
  }
  clearMainCache()
  mainPending.clear()
  for (const url of thumbnailCache.values()) {
    URL.revokeObjectURL(url)
  }
  thumbnailCache.clear()
  thumbnailPending.clear()
  thumbnailVersion.value += 1
  currentEntry.value = null
}

async function initializePreview() {
  releaseResources()
  preview.value = null
  metadataLoading.value = true
  overallError.value = ''
  currentImageError.value = ''
  currentImageLoading.value = false
  currentPosition.value = 0
  pageInput.value = '1'
  naturalSize.value = { width: 0, height: 0 }
  fitMode.value = 'fit'
  manualZoom.value = 1
  thumbnailErrors.value = new Set()
  resetPanAndScroll()

  const generation = chapterGeneration
  try {
    if (typeof previewCommands.getChapterPreview !== 'function') {
      throw new Error('章节预览命令尚未集成，请等待后端绑定更新')
    }
    const result = await previewCommands.getChapterPreview(props.comic, props.chapter.chapterId)
    if (result.status === 'error') {
      throw new Error(result.error.message)
    }
    if (generation !== chapterGeneration) {
      return
    }
    preview.value = result.data
    if (result.data.images.length > 0) {
      void loadCurrentImage()
    }
  } catch (error) {
    if (generation === chapterGeneration) {
      overallError.value = errorMessage(error)
    }
  } finally {
    if (generation === chapterGeneration) {
      metadataLoading.value = false
    }
  }
}

watch(preloadEnabled, (enabled) => {
  if (enabled) {
    schedulePreloads()
  } else {
    if (preloadTimer !== undefined) {
      clearTimeout(preloadTimer)
    }
    pruneMainCache()
  }
})

watch(
  () => [props.comic.id, props.chapter.chapterId],
  () => {
    void initializePreview()
  },
)

watch([showThumbnails, showSettings, compactThumbsOpen, compactSettingsOpen], () => {
  void nextTick(updateViewportSize)
})

onMounted(() => {
  previousFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null
  rootRef.value?.focus({ preventScroll: true })
  window.addEventListener('keydown', handleKeydown)
  document.addEventListener('fullscreenchange', handleFullscreenChange)

  thumbnailObserver = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (!entry.isIntersecting) {
          continue
        }
        const index = Number((entry.target as HTMLElement).dataset.imageIndex)
        if (Number.isInteger(index)) {
          void loadThumbnail(index)
        }
      }
    },
    { rootMargin: '160px 0px' },
  )
  for (const element of thumbnailElements.values()) {
    thumbnailObserver.observe(element)
  }

  if (viewportRef.value !== null) {
    viewportObserver = new ResizeObserver(updateViewportSize)
    viewportObserver.observe(viewportRef.value)
  }
  updateViewportSize()

  compactMedia = window.matchMedia('(max-width: 1100px)')
  compactMedia.addEventListener('change', handleCompactChange)
  handleCompactChange()
  void initializePreview()
})

onUnmounted(() => {
  releaseResources()
  window.removeEventListener('keydown', handleKeydown)
  document.removeEventListener('fullscreenchange', handleFullscreenChange)
  thumbnailObserver?.disconnect()
  viewportObserver?.disconnect()
  compactMedia?.removeEventListener('change', handleCompactChange)
  if (feedbackTimer !== undefined) {
    clearTimeout(feedbackTimer)
  }
  previousFocus?.focus({ preventScroll: true })
})
</script>

<template>
  <div
    ref="rootRef"
    class="chapter-preview"
    role="dialog"
    aria-modal="true"
    :aria-label="`预览 ${chapter.chapterTitle}`"
    tabindex="-1">
    <section class="chapter-preview__reader">
      <header class="preview-header">
        <button type="button" class="preview-back" title="返回章节详情（Esc）" @click="closePreview">
          <PhArrowLeft :size="16" />
          <span>返回章节详情</span>
          <kbd>Esc</kbd>
        </button>
        <span class="preview-header__separator" />
        <div class="preview-header__title">
          <strong>{{ preview?.chapterTitle ?? chapter.chapterTitle }}</strong>
          <span>{{ comic.name }} · JM {{ chapter.chapterId }}</span>
        </div>
        <span class="preview-source" :class="{ 'is-online': currentSource === 'Online' }">
          <i />{{ metadataLoading ? '正在获取' : sourceText }}
        </span>
        <span v-if="preview !== null" class="preview-page-count num">{{ totalPages }} PAGES</span>
        <div class="preview-header__actions">
          <button
            v-if="currentSource === 'Local'"
            type="button"
            class="preview-action"
            title="打开本话本地目录"
            @click="openChapterDirectory">
            <PhFolderOpen :size="16" />打开目录
          </button>
          <button
            v-if="!isDownloaded"
            type="button"
            class="preview-action preview-action--brand"
            :disabled="downloading || downloadTaskActive"
            :title="downloadTaskActive ? '本话已有下载任务' : '仅创建本话下载任务'"
            @click="downloadCurrentChapter">
            <PhDownloadSimple :size="16" />
            {{ downloading ? '创建中…' : downloadTaskActive ? '下载任务已存在' : '下载本话' }}
          </button>
          <button type="button" class="preview-close" aria-label="关闭预览" title="关闭预览" @click="closePreview">
            <PhX :size="18" />
          </button>
        </div>
      </header>

      <div
        v-if="showLocalFallbackNotice"
        class="preview-notice"
        role="status">
        <PhWarningCircle :size="15" />本地图片不可用或本地优先策略已回退，当前使用在线预览。
      </div>
      <div v-if="feedback !== ''" class="preview-feedback" :class="{ 'is-error': feedbackIsError }" role="status">
        {{ feedback }}
      </div>

      <div class="preview-body">
        <aside v-show="thumbnailsVisible" class="preview-thumbnails" aria-label="页面缩略图">
          <div class="preview-panel-heading">
            <span>页面导航</span>
            <span class="num">{{ totalPages }}</span>
          </div>
          <div class="preview-thumbnail-list">
            <button
              v-for="(image, position) in preview?.images ?? []"
              :key="image.index"
              :ref="(element) => setThumbnailRef(image.index, element)"
              type="button"
              class="preview-thumbnail"
              :class="{ 'is-active': position === currentPosition }"
              :data-image-index="image.index"
              :aria-label="`转到第 ${position + 1} 页：${image.name}`"
              :aria-current="position === currentPosition ? 'page' : undefined"
              :title="`第 ${position + 1} 页 · ${image.name}`"
              @click="goToPage(position + 1)">
              <span class="preview-thumbnail__page num">{{ String(position + 1).padStart(2, '0') }}</span>
              <span class="preview-thumbnail__image">
                <img
                  v-if="getThumbnailUrl(image.index) !== undefined"
                  :src="getThumbnailUrl(image.index)"
                  :alt="image.name"
                  draggable="false" />
                <PhWarningCircle v-else-if="thumbnailErrors.has(image.index)" :size="22" />
                <PhImage v-else :size="22" />
              </span>
            </button>
          </div>
          <div class="preview-thumbnails__foot">
            {{ preloadEnabled ? '已启用相邻 2 页预加载' : '相邻页预加载已关闭' }}
          </div>
        </aside>

        <main class="preview-canvas" aria-label="单页图片画布">
          <div
            ref="viewportRef"
            class="preview-viewport"
            @wheel.ctrl.prevent="handleWheel">
            <div class="preview-page-stage" :style="pageStageStyle">
              <div
                v-if="currentEntry !== null"
                class="preview-image-frame"
                :class="{ 'is-pannable': canPan, 'is-panning': panning }"
                :style="imageFrameStyle"
                @pointerdown="startPan"
                @pointermove="movePan"
                @pointerup="stopPan"
                @pointercancel="stopPan"
                @dblclick="toggleDoubleClickZoom">
                <img
                  :key="currentEntry.url"
                  :src="currentEntry.url"
                  :alt="`第 ${currentPage} 页：${currentEntry.name}`"
                  draggable="false"
                  @load="handleCurrentImageLoad"
                  @error="handleCurrentImageError" />
              </div>
            </div>

            <div v-if="metadataLoading" class="preview-state" role="status">
              <span class="preview-spinner" />
              <strong>正在获取图片列表</strong>
              <span>章节信息加载后会优先显示第一页</span>
            </div>
            <div v-else-if="overallError !== ''" class="preview-state preview-state--error" role="alert">
              <PhWarningCircle :size="34" />
              <strong>无法打开本话预览</strong>
              <span>{{ overallError }}</span>
              <button type="button" class="preview-retry" @click="initializePreview">
                <PhArrowClockwise :size="15" />重试
              </button>
            </div>
            <div v-else-if="preview !== null && totalPages === 0" class="preview-state" role="status">
              <PhImage :size="36" />
              <strong>本话暂无可预览图片</strong>
              <button type="button" class="preview-retry" @click="initializePreview">
                <PhArrowClockwise :size="15" />重新获取
              </button>
            </div>
            <div v-else-if="currentImageError !== ''" class="preview-state preview-state--error" role="alert">
              <PhWarningCircle :size="34" />
              <strong>第 {{ currentPage }} 页加载失败</strong>
              <span>{{ currentImageError }}</span>
              <div class="preview-state__actions">
                <button type="button" class="preview-retry" @click="retryCurrentImage">
                  <PhArrowClockwise :size="15" />重试当前页
                </button>
                <button
                  v-if="currentPage < totalPages"
                  type="button"
                  class="preview-retry"
                  @click="goToPage(currentPage + 1)">
                  下一页<PhCaretRight :size="15" />
                </button>
              </div>
            </div>
            <div v-else-if="currentImageLoading || currentEntry === null" class="preview-state" role="status">
              <span class="preview-spinner" />
              <strong>正在加载第 {{ currentPage }} 页</strong>
              <span>{{ currentImage?.name }}</span>
            </div>
          </div>

          <span v-if="totalPages > 0" class="preview-canvas__chip preview-canvas__chip--left">
            <PhImage :size="13" />第 <strong class="num">{{ currentPage }}</strong> / {{ totalPages }} 页
          </span>
          <span v-if="currentEntry !== null && naturalSize.width > 0" class="preview-canvas__chip preview-canvas__chip--right num">
            {{ naturalSize.width }} × {{ naturalSize.height }} · {{ zoomPercent }}%
          </span>
          <button
            type="button"
            class="preview-page-nav preview-page-nav--previous"
            aria-label="上一页"
            title="上一页（← / PageUp）"
            :disabled="currentPage <= 1 || totalPages === 0"
            @click="goToPage(currentPage - 1)">
            <PhCaretLeft :size="23" />
          </button>
          <button
            type="button"
            class="preview-page-nav preview-page-nav--next"
            aria-label="下一页"
            title="下一页（→ / PageDown）"
            :disabled="currentPage >= totalPages || totalPages === 0"
            @click="goToPage(currentPage + 1)">
            <PhCaretRight :size="23" />
          </button>
        </main>

        <aside v-show="settingsVisible" class="preview-settings" aria-label="阅读设置">
          <div class="preview-panel-heading">
            <span><PhSlidersHorizontal :size="15" />预览设置</span>
            <button type="button" title="折叠设置" aria-label="折叠设置" @click="toggleSettings"><PhX :size="14" /></button>
          </div>

          <section class="preview-settings__section">
            <div class="preview-settings__label"><span>阅读模式</span><strong>单页</strong></div>
            <div class="preview-reading-mode">单页阅读<span>连续滚动将在后续版本提供</span></div>
          </section>

          <section class="preview-settings__section">
            <div class="preview-settings__label"><span>图片适配</span><strong class="num">{{ zoomPercent }}%</strong></div>
            <div class="preview-fit-options" role="group" aria-label="图片适配方式">
              <button type="button" :class="{ 'is-active': fitMode === 'fit' }" @click="setFitMode('fit')">适应窗口</button>
              <button type="button" :class="{ 'is-active': fitMode === 'width' }" @click="setFitMode('width')">适应宽度</button>
              <button type="button" :class="{ 'is-active': fitMode === 'original' }" @click="setFitMode('original')">原始尺寸</button>
            </div>
            <label class="preview-setting-toggle">
              <span>显示页面缩略图</span>
              <input type="checkbox" :checked="thumbnailsVisible" @change="toggleThumbnails" />
            </label>
            <label class="preview-setting-toggle">
              <span>预加载相邻 2 页</span>
              <input v-model="preloadEnabled" type="checkbox" />
            </label>
            <label class="preview-zoom-slider">
              <span>手动缩放</span>
              <input
                type="range"
                min="25"
                max="400"
                step="5"
                :value="zoomPercent"
                :disabled="currentEntry === null"
                aria-label="缩放百分比"
                @input="handleZoomInput" />
            </label>
          </section>

          <section class="preview-settings__section">
            <div class="preview-settings__label">
              <span>当前图片</span>
              <strong :class="{ 'is-error': currentImageError !== '' }">
                {{ currentImageError !== '' ? '加载失败' : currentImageLoading ? '加载中' : currentEntry !== null ? '已就绪' : '未加载' }}
              </strong>
            </div>
            <div class="preview-image-info">
              <div class="preview-image-info__name" :title="currentEntry?.name ?? currentImage?.name">
                <PhImage :size="14" />{{ currentEntry?.name ?? currentImage?.name ?? '—' }}
              </div>
              <dl>
                <div><dt>原始尺寸</dt><dd class="num">{{ naturalSize.width > 0 ? `${naturalSize.width} × ${naturalSize.height}` : '—' }}</dd></div>
                <div><dt>文件大小</dt><dd class="num">{{ currentEntry !== null ? formatBytes(currentEntry.byteLength) : '—' }}</dd></div>
                <div><dt>图片来源</dt><dd>{{ currentEntry !== null ? sourceText : '—' }}</dd></div>
                <div><dt>图片格式</dt><dd>{{ currentEntry !== null ? formatMime(currentEntry.mime) : '—' }}</dd></div>
              </dl>
            </div>
          </section>

          <section class="preview-shortcuts">
            <strong>键盘快捷键</strong>
            <div><span>上一页 / 下一页</span><span><kbd>←</kbd><kbd>→</kbd></span></div>
            <div><span>放大 / 缩小</span><span><kbd>+</kbd><kbd>−</kbd></span></div>
            <div><span>适应窗口</span><kbd>0</kbd></div>
            <div><span>关闭预览</span><kbd>Esc</kbd></div>
          </section>
        </aside>
      </div>

      <footer class="preview-footer">
        <div class="preview-footer__pages">
          <button type="button" aria-label="上一页" title="上一页" :disabled="currentPage <= 1" @click="goToPage(currentPage - 1)">
            <PhCaretLeft :size="16" />
          </button>
          <input
            v-model="pageInput"
            class="num"
            type="number"
            min="1"
            :max="totalPages"
            :disabled="totalPages === 0"
            aria-label="当前页码"
            title="输入页码后按 Enter"
            @keydown.enter.prevent="commitPageInput"
            @blur="commitPageInput" />
          <span class="num">/ {{ totalPages }}</span>
          <button type="button" aria-label="下一页" title="下一页" :disabled="currentPage >= totalPages" @click="goToPage(currentPage + 1)">
            <PhCaretRight :size="16" />
          </button>
        </div>
        <span class="preview-footer__divider" />
        <div class="preview-footer__zoom">
          <button type="button" aria-label="缩小" title="缩小（-）" :disabled="currentEntry === null" @click="zoomOut"><PhMinus :size="15" /></button>
          <span class="num">{{ zoomPercent }}%</span>
          <button type="button" aria-label="放大" title="放大（+）" :disabled="currentEntry === null" @click="zoomIn"><PhPlus :size="15" /></button>
          <select :value="fitMode" aria-label="图片适配方式" title="图片适配方式" @change="handleFitSelection">
            <option value="fit">适应窗口</option>
            <option value="width">适应宽度</option>
            <option value="original">原始尺寸</option>
            <option value="manual" disabled>自由缩放</option>
          </select>
        </div>
        <div class="preview-footer__right">
          <span>Ctrl + 滚轮缩放 · 双击适应 / 100% · 放大后拖动</span>
          <button type="button" title="切换缩略图栏" :aria-pressed="thumbnailsVisible" @click="toggleThumbnails">
            <PhSidebarSimple :size="16" /><span>缩略图</span>
          </button>
          <button type="button" title="切换阅读设置" :aria-pressed="settingsVisible" @click="toggleSettings">
            <PhSlidersHorizontal :size="16" /><span>设置</span>
          </button>
          <button type="button" :title="isFullscreen ? '退出全屏' : '全屏阅读'" @click="toggleFullscreen">
            <PhArrowsOut :size="16" /><span>{{ isFullscreen ? '退出全屏' : '全屏阅读' }}</span>
          </button>
        </div>
      </footer>
    </section>
  </div>
</template>

<style scoped>
.chapter-preview {
  position: fixed;
  z-index: 40;
  inset: 64px 0 0;
  padding: 18px 24px 22px;
  background: rgba(29, 23, 18, .62);
  backdrop-filter: blur(5px);
  outline: none;
  color: var(--ink-900);
}
.chapter-preview:fullscreen { inset: 0; padding: 12px; background: #17120d; }
.chapter-preview button,
.chapter-preview input,
.chapter-preview select { font-family: var(--font-ui); }
.chapter-preview button:focus-visible,
.chapter-preview input:focus-visible,
.chapter-preview select:focus-visible {
  outline: 2px solid var(--brand-400);
  outline-offset: 2px;
}
.chapter-preview__reader {
  width: 100%;
  height: 100%;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  border: 1px solid rgba(255, 255, 255, .15);
  border-radius: 17px;
  background: #211d1a;
  box-shadow: 0 30px 90px rgba(22, 15, 9, .45), 0 2px 8px rgba(22, 15, 9, .25);
}
.preview-header {
  position: relative;
  z-index: 12;
  flex: none;
  min-height: 66px;
  padding: 9px 14px;
  display: flex;
  align-items: center;
  gap: 11px;
  border-bottom: 1px solid #ded2c3;
  background: linear-gradient(180deg, #fffcf7, #faf4eb);
}
.preview-back,
.preview-action,
.preview-close {
  height: 34px;
  border: 1px solid var(--line-strong);
  border-radius: 9px;
  background: #fff;
  color: var(--ink-700);
  cursor: pointer;
}
.preview-back { padding: 0 10px; display: flex; align-items: center; gap: 6px; font-size: 11.5px; font-weight: 600; }
.preview-back kbd { margin-left: 3px; padding: 3px 4px; border: 1px solid var(--line); border-radius: 4px; font: 9px var(--font-num); color: var(--ink-400); }
.preview-header__separator { width: 1px; height: 28px; flex: none; background: var(--line-strong); }
.preview-header__title { min-width: 0; display: flex; flex-direction: column; gap: 4px; }
.preview-header__title strong { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 14px; }
.preview-header__title span { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 9.5px; color: var(--ink-500); }
.preview-source,
.preview-page-count {
  flex: none;
  height: 23px;
  padding: 0 8px;
  display: inline-flex;
  align-items: center;
  gap: 5px;
  border: 1px solid var(--success-line);
  border-radius: 7px;
  background: var(--success-100);
  color: var(--success-600);
  font-size: 10px;
  font-weight: 600;
  white-space: nowrap;
}
.preview-source i { width: 6px; height: 6px; border-radius: 50%; background: var(--success-500); }
.preview-source.is-online { border-color: #f1d9a6; background: var(--warn-100); color: var(--warn-600); }
.preview-source.is-online i { background: var(--warn-500); }
.preview-page-count { border-color: #e7ddd0; background: #fff; color: var(--ink-600); }
.preview-header__actions { margin-left: auto; display: flex; align-items: center; gap: 7px; flex: none; }
.preview-action { padding: 0 10px; display: inline-flex; align-items: center; gap: 6px; font-size: 11px; font-weight: 600; }
.preview-action:disabled { opacity: .5; cursor: default; }
.preview-action--brand { border-color: #e06205; background: var(--brand-500); color: #fff; }
.preview-close { width: 34px; display: grid; place-items: center; }
.preview-notice,
.preview-feedback {
  flex: none;
  min-height: 30px;
  padding: 6px 14px;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  border-bottom: 1px solid #f1d9a6;
  background: #fff3d9;
  color: #8b5d0b;
  font-size: 11px;
}
.preview-feedback { position: absolute; z-index: 30; top: 80px; left: 50%; transform: translateX(-50%); max-width: min(620px, 90%); border: 1px solid #c4e9d8; border-radius: 9px; background: #e6f7ef; color: #187a53; box-shadow: var(--shadow-2); }
.preview-feedback.is-error { border-color: #f3c7c7; background: #fcebeb; color: #b83636; }
.preview-body { position: relative; flex: 1; min-height: 0; display: flex; overflow: hidden; }
.preview-thumbnails {
  width: 142px;
  flex: none;
  min-height: 0;
  display: flex;
  flex-direction: column;
  border-right: 1px solid #3b332d;
  background: #27221f;
  color: #d8cec4;
}
.preview-panel-heading { flex: none; height: 43px; padding: 0 12px; display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 10px; font-weight: 600; }
.preview-panel-heading > span { display: inline-flex; align-items: center; gap: 6px; }
.preview-panel-heading > span:last-child:not(:first-child) { color: #8f8175; font-weight: 400; }
.preview-panel-heading button { width: 24px; height: 24px; padding: 0; display: grid; place-items: center; border: 0; border-radius: 6px; background: transparent; color: inherit; cursor: pointer; }
.preview-thumbnail-list { flex: 1; min-height: 0; padding: 0 9px 10px; display: flex; flex-direction: column; gap: 8px; overflow-y: auto; }
.preview-thumbnail { position: relative; flex: none; height: 112px; padding: 5px 5px 5px 23px; display: flex; border: 1px solid #463c34; border-radius: 8px; background: #302923; color: #aa9b8e; cursor: pointer; }
.preview-thumbnail.is-active { border-color: var(--brand-400); box-shadow: 0 0 0 2px rgba(255, 122, 0, .14); color: #ffad66; }
.preview-thumbnail__page { position: absolute; left: 6px; top: 8px; font-size: 9px; writing-mode: vertical-rl; }
.preview-thumbnail__image { width: 100%; height: 100%; display: grid; place-items: center; overflow: hidden; border-radius: 4px; background: #1d1916; color: #6f6257; }
.preview-thumbnail__image img { width: 100%; height: 100%; display: block; object-fit: contain; }
.preview-thumbnails__foot { flex: none; padding: 9px 7px; border-top: 1px solid #3b332d; color: #8f8175; text-align: center; font-size: 9px; }
.preview-canvas { position: relative; flex: 1; min-width: 0; min-height: 0; overflow: hidden; background: #1d1916; }
.preview-viewport { position: absolute; inset: 0; overflow: auto; overscroll-behavior: contain; }
.preview-page-stage { min-width: 100%; min-height: 100%; display: grid; place-items: center; }
.preview-image-frame { flex: none; overflow: hidden; background: #f8f4ec; box-shadow: 0 8px 30px rgba(0, 0, 0, .42); user-select: none; touch-action: none; }
.preview-image-frame.is-pannable { cursor: grab; }
.preview-image-frame.is-panning { cursor: grabbing; }
.preview-image-frame img { width: 100%; height: 100%; display: block; pointer-events: none; }
.preview-canvas__chip { position: absolute; z-index: 3; top: 13px; height: 24px; padding: 0 8px; display: inline-flex; align-items: center; gap: 4px; border: 1px solid #3d342e; border-radius: 7px; background: rgba(37, 31, 27, .86); color: #b8aa9d; font-size: 9.5px; pointer-events: none; }
.preview-canvas__chip--left { left: 14px; }
.preview-canvas__chip--right { right: 14px; }
.preview-canvas__chip strong { color: #eee4d9; }
.preview-page-nav { position: absolute; z-index: 4; top: 50%; width: 38px; height: 58px; padding: 0; display: grid; place-items: center; transform: translateY(-50%); border: 1px solid #40362f; border-radius: 10px; background: rgba(42, 35, 30, .85); color: #c8bbae; cursor: pointer; }
.preview-page-nav:hover:not(:disabled) { background: #4a3b30; color: #fff; }
.preview-page-nav:disabled { opacity: .25; cursor: default; }
.preview-page-nav--previous { left: 12px; }
.preview-page-nav--next { right: 12px; }
.preview-state { position: absolute; z-index: 5; inset: 0; padding: 28px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; background: #1d1916; color: #9c8e82; text-align: center; font-size: 11px; }
.preview-state strong { color: #e6dbd0; font-size: 14px; }
.preview-state > span:not(.preview-spinner) { max-width: 520px; overflow-wrap: anywhere; }
.preview-state--error > svg { color: #e28b68; }
.preview-state__actions { display: flex; gap: 8px; }
.preview-retry { height: 32px; padding: 0 11px; display: inline-flex; align-items: center; gap: 6px; border: 1px solid #655346; border-radius: 8px; background: #352b25; color: #eee1d5; cursor: pointer; }
.preview-spinner { width: 26px; height: 26px; border: 2px solid #55483e; border-top-color: var(--brand-400); border-radius: 50%; animation: preview-spin .8s linear infinite; }
@keyframes preview-spin { to { transform: rotate(360deg); } }
.preview-settings { width: 224px; flex: none; min-height: 0; padding-bottom: 12px; overflow-y: auto; border-left: 1px solid #3b332d; background: #27221f; color: #d8cec4; }
.preview-settings__section { margin: 0 11px; padding: 12px 0; border-top: 1px solid #3c332d; }
.preview-settings__label { margin-bottom: 9px; display: flex; align-items: center; justify-content: space-between; gap: 8px; color: #a99b8e; font-size: 9.5px; }
.preview-settings__label strong { color: #65bd97; font-weight: 500; }
.preview-settings__label strong.is-error { color: #e28b68; }
.preview-reading-mode { padding: 8px 9px; border: 1px solid #544437; border-radius: 7px; background: #382e27; color: #f0dfcf; font-size: 10.5px; }
.preview-reading-mode span { margin-top: 5px; display: block; color: #8f8175; font-size: 8.5px; line-height: 1.4; }
.preview-fit-options { display: grid; grid-template-columns: repeat(3, 1fr); gap: 3px; padding: 3px; border-radius: 7px; background: #1e1a17; }
.preview-fit-options button { min-width: 0; height: 27px; padding: 0 3px; border: 0; border-radius: 5px; background: transparent; color: #9e9084; font-size: 9px; cursor: pointer; }
.preview-fit-options button.is-active { background: #48382c; color: #ffb579; }
.preview-setting-toggle { min-height: 34px; display: flex; align-items: center; justify-content: space-between; gap: 8px; color: #b8aa9e; font-size: 10px; cursor: pointer; }
.preview-setting-toggle input { accent-color: var(--brand-500); }
.preview-zoom-slider { display: flex; flex-direction: column; gap: 7px; color: #9e9084; font-size: 9.5px; }
.preview-zoom-slider input { width: 100%; accent-color: var(--brand-500); }
.preview-image-info { padding: 9px; border: 1px solid #40362f; border-radius: 8px; background: #211c19; }
.preview-image-info__name { display: flex; align-items: center; gap: 5px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: #e2d5ca; font-size: 10px; }
.preview-image-info dl { margin: 10px 0 0; display: grid; grid-template-columns: 1fr 1fr; gap: 10px 5px; }
.preview-image-info dl div { min-width: 0; }
.preview-image-info dt { color: #807266; font-size: 8px; }
.preview-image-info dd { margin: 3px 0 0; overflow: hidden; text-overflow: ellipsis; color: #d7c9bc; font-size: 9px; white-space: nowrap; }
.preview-shortcuts { margin: 0 11px; padding-top: 12px; border-top: 1px solid #3c332d; }
.preview-shortcuts > strong { display: block; margin-bottom: 7px; color: #8f8175; font-size: 9px; }
.preview-shortcuts > div { min-height: 24px; display: flex; align-items: center; justify-content: space-between; gap: 7px; color: #9f9185; font-size: 9px; }
.preview-shortcuts > div > span:last-child { display: flex; gap: 3px; }
.preview-shortcuts kbd { min-width: 19px; height: 18px; padding: 0 4px; display: inline-grid; place-items: center; border: 1px solid #4b4037; border-radius: 4px; background: #302923; color: #c7b9ac; font: 9px var(--font-num); }
.preview-footer { flex: none; min-height: 54px; padding: 8px 13px; display: flex; align-items: center; gap: 12px; border-top: 1px solid #3b332d; background: #27221f; color: #c7b9ac; }
.preview-footer button { height: 29px; min-width: 29px; padding: 0 7px; display: inline-flex; align-items: center; justify-content: center; gap: 5px; border: 1px solid #493e35; border-radius: 7px; background: #2f2823; color: #c7b9ac; font-size: 10px; cursor: pointer; }
.preview-footer button:hover:not(:disabled) { border-color: #78604d; color: #fff; }
.preview-footer button:disabled { opacity: .35; cursor: default; }
.preview-footer__pages,
.preview-footer__zoom,
.preview-footer__right { display: flex; align-items: center; gap: 5px; }
.preview-footer__pages input { width: 42px; height: 29px; padding: 0 4px; border: 1px solid #bd5e20; border-radius: 7px; background: #382920; color: #ffad66; text-align: center; font-size: 11px; font-weight: 600; appearance: textfield; }
.preview-footer__pages input::-webkit-inner-spin-button { appearance: none; }
.preview-footer__pages > span { color: #8f8175; font-size: 10px; }
.preview-footer__divider { width: 1px; height: 24px; background: #453a32; }
.preview-footer__zoom > span { width: 42px; text-align: center; font-size: 10px; }
.preview-footer__zoom select { height: 29px; margin-left: 5px; padding: 0 7px; border: 1px solid #493e35; border-radius: 7px; background: #2f2823; color: #c7b9ac; font-size: 10px; }
.preview-footer__right { margin-left: auto; }
.preview-footer__right > span { margin-right: 5px; color: #7f7165; font-size: 9px; white-space: nowrap; }
@media (max-width: 1350px) {
  .chapter-preview { padding: 12px; }
  .preview-thumbnails { width: 122px; }
  .preview-settings { width: 205px; }
  .preview-footer__right > span { display: none; }
  .preview-header__title span { display: none; }
}
@media (max-width: 1100px) {
  .preview-thumbnails,
  .preview-settings { position: absolute; z-index: 10; top: 0; bottom: 0; width: 220px; box-shadow: 0 0 28px rgba(0, 0, 0, .45); }
  .preview-thumbnails { left: 0; }
  .preview-settings { right: 0; }
  .preview-header { gap: 7px; padding: 8px 10px; }
  .preview-back span,
  .preview-back kbd,
  .preview-header__separator,
  .preview-page-count { display: none; }
  .preview-back { width: 34px; padding: 0; justify-content: center; }
  .preview-footer { gap: 7px; flex-wrap: wrap; }
  .preview-footer__right button span { display: none; }
}
@media (max-width: 720px) {
  .chapter-preview { padding: 0; }
  .chapter-preview__reader { border-radius: 0; }
  .preview-source,
  .preview-action { display: none; }
  .preview-header__title strong { font-size: 12px; }
  .preview-footer__divider { display: none; }
  .preview-footer__right { margin-left: 0; }
  .preview-page-nav { width: 32px; height: 48px; }
}
</style>
