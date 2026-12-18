import { DownloadEvent } from './bindings.ts'

export type CurrentTabName = 'search' | 'favorite' | 'weekly' | 'downloaded' | 'chapter'
export type ProgressesPaneTabName = 'uncompleted' | 'completed' | 'export'

export type ProgressData = Extract<DownloadEvent, { event: 'TaskCreate' }>['data'] & {
  percentage: number
  indicator: string
}

// 列表组件用 useTemplateRef 访问 SelectionArea 实例上的 selection；这里显式声明用到的形状，避免依赖组件实例的宽松类型
export type SelectionAreaApi = {
  selection?: {
    clearSelection: () => void
    select: (elements: Element[]) => void
  }
}
