//! 后端返回值的判读与外层处理。

/** 命令失败时抛出的是后端 `AppError` 对象，取其 `message`。 */
export function errorMessage(error: unknown): string {
  if (typeof error === 'object' && error !== null && 'message' in error) {
    return String((error as { message: unknown }).message)
  }
  return String(error)
}

/** 一页列表；`total` 为 null 表示上游没有总数。 */
export interface Page<T> {
  items: T[]
  total: number | null
}

/** `{content,total}` 形态的分页响应。 */
export function paged<T>(r: { content: T[]; total: number }): Page<T> {
  return { items: r.content, total: r.total }
}

/** 一次返回全部条目的响应。 */
export function whole<T>(items: T[]): Page<T> {
  return { items, total: null }
}

const OK = new Set(['ok', 'success'])

/** 上游把业务结果放在 `status` 里：非成功直接抛出 `msg`。 */
export function expectOk<T extends { status: string; msg: string }>(r: T): T {
  if (!OK.has(r.status)) throw new Error(r.msg || '操作失败')
  return r
}
