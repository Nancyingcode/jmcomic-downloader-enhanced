import { type Comic, commands } from './bindings.ts'

// 详情接口比搜索接口重，卡片展开详情时共享缓存并限制并发，避免批量打开压垮 API
const MAX_CONCURRENT_DETAIL_REQUESTS = 3

const detailCache = new Map<number, Comic>()
let activeDetailRequests = 0
const pendingDetailRequests: Array<() => void> = []

export function rememberComicDetail(comic: Comic) {
  detailCache.set(comic.id, comic)
}

export function getCachedComicDetail(comicId: number): Comic | undefined {
  return detailCache.get(comicId)
}

async function acquireDetailSlot() {
  while (activeDetailRequests >= MAX_CONCURRENT_DETAIL_REQUESTS) {
    await new Promise<void>((resolve) => pendingDetailRequests.push(resolve))
  }
  activeDetailRequests += 1
}

export async function getComicDetail(comicId: number): Promise<Comic | undefined> {
  const cachedDetail = detailCache.get(comicId)
  if (cachedDetail !== undefined) {
    return cachedDetail
  }

  await acquireDetailSlot()
  try {
    const cachedAfterWaiting = detailCache.get(comicId)
    if (cachedAfterWaiting !== undefined) {
      return cachedAfterWaiting
    }
    const result = await commands.getComic(comicId)
    if (result.status === 'error') {
      console.error(result.error)
      return undefined
    }
    detailCache.set(comicId, result.data)
    return result.data
  } finally {
    activeDetailRequests -= 1
    pendingDetailRequests.shift()?.()
  }
}
