import { onBeforeUnmount, toValue, watch, type MaybeRefOrGetter } from 'vue'

const handlers: (() => boolean)[] = []

/** 页面局部拦截（如退出多选、关闭面板）；返回 true 表示已消费。 */
export function pushBackHandler(handler: () => boolean): void {
  handlers.push(handler)
}

export function removeBackHandler(handler: () => boolean): void {
  const index = handlers.indexOf(handler)
  if (index >= 0) handlers.splice(index, 1)
}

export function runBackHandlers(): boolean {
  for (let i = handlers.length - 1; i >= 0; i -= 1) {
    if (handlers[i]()) return true
  }
  return false
}

/** 为真时压栈，关闭或卸载时自动移除。 */
export function useBackIntercept(active: MaybeRefOrGetter<boolean>, handler: () => boolean): void {
  watch(
    () => toValue(active),
    (on) => (on ? pushBackHandler(handler) : removeBackHandler(handler)),
    { immediate: true },
  )
  onBeforeUnmount(() => removeBackHandler(handler))
}
