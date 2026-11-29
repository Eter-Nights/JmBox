import { useQuery } from '@tanstack/vue-query'

import { commands } from '../bindings'

export function usePromote() {
  return useQuery({
    queryKey: ['promote'],
    queryFn: () => commands.promoteGet(),
    staleTime: 10 * 60_000,
  })
}

export function useCategories() {
  return useQuery({
    queryKey: ['categories'],
    queryFn: () => commands.categoriesGet(),
    staleTime: 10 * 60_000,
  })
}

export function useWeekInfo() {
  return useQuery({
    queryKey: ['weekInfo'],
    queryFn: () => commands.weekInfoGet(),
    staleTime: 10 * 60_000,
  })
}
