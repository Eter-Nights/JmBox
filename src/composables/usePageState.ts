import { computed, type ComputedRef, type WritableComputedRef } from 'vue'
import { useRoute, useRouter } from 'vue-router'

/**
 * 页面状态：筛选条件放进 URL query。
 * 详情页会卸载列表页，URL 是唯一跨挂载存活的状态载体。
 */

/** 单个状态项的解析规则。 */
export interface PageStateCodec<T extends string = string> {
  fallback: T
  /** 非法值返回 null，由调用方回落默认值。 */
  parse: (raw: string) => T | null
}

export function text(fallback = ''): PageStateCodec {
  return { fallback, parse: (raw) => (raw === '' ? null : raw) }
}

/** 固定取值集合（排序、类型等）。 */
export function choice<T extends string>(fallback: T, options: readonly string[]): PageStateCodec<T> {
  return { fallback, parse: (raw) => (options.includes(raw) ? (raw as T) : null) }
}

export type PageStateSchema = Record<string, PageStateCodec>

interface PageState<S extends PageStateSchema = PageStateSchema> {
  state: ComputedRef<Record<string, string>>
  /** 合并写入；与默认值相同的键从 URL 中删除。 */
  patch: (changes: Record<string, string>) => void
  /** 单个状态项，可直接 v-model。 */
  field: <K extends keyof S & string>(key: K) => WritableComputedRef<S[K]['fallback']>
}

export function usePageState<S extends PageStateSchema>(schema: S): PageState<S> {
  const route = useRoute()
  const router = useRouter()
  const keys = Object.keys(schema)

  const state = computed(() => {
    const result: Record<string, string> = {}
    for (const key of keys) {
      const raw = route.query[key]
      const parsed = typeof raw === 'string' ? schema[key].parse(raw) : null
      result[key] = parsed ?? schema[key].fallback
    }
    return result
  })

  function patch(changes: Record<string, string>): void {
    const query = { ...route.query }
    let dirty = false
    for (const [key, value] of Object.entries(changes)) {
      if (!(key in schema)) continue
      if (value === '' || value === schema[key].fallback) {
        if (key in query) {
          delete query[key]
          dirty = true
        }
      } else if (query[key] !== value) {
        query[key] = value
        dirty = true
      }
    }
    // replace：筛选不写进历史，返回键仍然一路退回上一页。
    if (dirty) void router.replace({ query })
  }

  const fields = new Map<string, WritableComputedRef<string>>()

  function field<K extends keyof S & string>(key: K): WritableComputedRef<S[K]['fallback']> {
    let writable = fields.get(key)
    if (!writable) {
      writable = computed({
        get: () => state.value[key] ?? '',
        set: (value: string) => patch({ [key]: value }),
      })
      fields.set(key, writable)
    }
    return writable as WritableComputedRef<S[K]['fallback']>
  }

  return { state, patch, field }
}
