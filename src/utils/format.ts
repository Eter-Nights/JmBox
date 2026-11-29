//! 展示用的格式化函数。

/** 计数缩写：12345 → 1.2万。 */
export function compactCount(n: number): string {
  if (n < 10000) return String(n)
  const text = (n / 10000).toFixed(1)
  return `${text.endsWith('.0') ? text.slice(0, -2) : text}万`
}

/** unix 秒时间戳 → yyyy-MM-dd；非时间戳文本原样返回。 */
export function formatDate(addtime: string): string {
  const seconds = Number(addtime)
  if (!Number.isInteger(seconds) || seconds <= 0) return addtime
  const date = new Date(seconds * 1000)
  const pad = (v: number) => String(v).padStart(2, '0')
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`
}

/** 字节数：B / KB / MB / GB。 */
export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / 1024 / 1024).toFixed(1)} MB`
  return `${(bytes / 1024 / 1024 / 1024).toFixed(2)} GB`
}
