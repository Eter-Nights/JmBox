import { ref } from 'vue'

import { errorMessage } from '../utils/response'

export type ToastKind = 'info' | 'success' | 'error'

export interface ToastItem {
  id: number
  text: string
  kind: ToastKind
}

export const toasts = ref<ToastItem[]>([])

let seq = 0

export function toast(text: string, kind: ToastKind = 'info'): void {
  const id = (seq += 1)
  toasts.value = [...toasts.value, { id, text, kind }]
  setTimeout(
    () => {
      toasts.value = toasts.value.filter((item) => item.id !== id)
    },
    kind === 'error' ? 3500 : 2200,
  )
}

export function toastError(error: unknown): void {
  toast(errorMessage(error), 'error')
}
