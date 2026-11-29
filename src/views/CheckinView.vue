<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useTemplateRef } from 'vue'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { Check } from '@lucide/vue'

import { commands, type DailyInfo, type DailyRecord } from '../bindings'
import { useScrollRestore } from '../composables/useScrollRestore'
import { user } from '../stores/session'
import { toast, toastError } from '../stores/toast'
import AsyncState from '../components/AsyncState.vue'
import PageShell from '../components/PageShell.vue'

// ---- 签到日历 ----

interface CalendarCell {
  day: number | null
  signed: boolean
  bonus: boolean
  today: boolean
}

function recordsOf(info: DailyInfo): Map<number, DailyRecord> {
  const map = new Map<number, DailyRecord>()
  for (const week of info.record) {
    for (const record of week) {
      const day = Number(record.date.trim().split('-').pop())
      if (Number.isInteger(day) && day > 0) map.set(day, record)
    }
  }
  return map
}

/** 当月日历：周一开头，补齐 42 格。 */
function monthRows(now: Date, records: Map<number, DailyRecord>): CalendarCell[][] {
  const leading = (new Date(now.getFullYear(), now.getMonth(), 1).getDay() + 6) % 7
  const daysInMonth = new Date(now.getFullYear(), now.getMonth() + 1, 0).getDate()
  const cells: CalendarCell[] = []
  const blank = (): CalendarCell => ({ day: null, signed: false, bonus: false, today: false })

  for (let i = 0; i < leading; i += 1) cells.push(blank())
  for (let day = 1; day <= daysInMonth; day += 1) {
    const record = records.get(day)
    cells.push({
      day,
      signed: record?.signed === true,
      bonus: record?.bonus === true,
      today: day === now.getDate(),
    })
  }
  while (cells.length < 42) cells.push(blank())

  const rows: CalendarCell[][] = []
  for (let index = 0; index < cells.length; index += 7) rows.push(cells.slice(index, index + 7))
  return rows
}

/** 连续签到天数：从今天或昨天向前回数。 */
function currentStreak(now: Date, records: Map<number, DailyRecord>): number {
  const signed = new Set<number>()
  for (const [day, record] of records) {
    if (record.signed === true) signed.add(day)
  }
  if (signed.size === 0) return 0

  let cursor = signed.has(now.getDate()) ? now.getDate() : now.getDate() - 1
  let streak = 0
  while (cursor >= 1 && signed.has(cursor)) {
    streak += 1
    cursor -= 1
  }
  return streak
}

/** 百分比字符串 → 0..7 天周期进度。 */
function cycleProgress(text: string): number {
  const percent = Number.parseFloat(text.trim().replace('%', '')) || 0
  return Math.min(Math.max(Math.round((percent / 100) * 7), 0), 7)
}

/** 活动名去掉「N月」前缀，空串返回 null。 */
function cleanEventName(name: string, month: number): string | null {
  const cleaned = name
    .trim()
    .replace(new RegExp(`^${month}月[\\s·._-]*`), '')
    .trim()
  return cleaned === '' ? null : cleaned
}

const queryClient = useQueryClient()
const weekdays = ['一', '二', '三', '四', '五', '六', '日']

const userId = computed(() => String(user.value?.uid ?? ''))
const dailyQuery = useQuery({
  queryKey: computed(() => ['daily', userId.value]),
  queryFn: () => commands.dailyGet(userId.value),
  enabled: computed(() => userId.value !== ''),
})

const now = ref(new Date())

function refreshNow(): void {
  if (!document.hidden) now.value = new Date()
}

onMounted(() => document.addEventListener('visibilitychange', refreshNow))
onBeforeUnmount(() => document.removeEventListener('visibilitychange', refreshNow))

const info = computed(() => dailyQuery.data.value)

const scroller = useTemplateRef<HTMLElement>('scroller')
useScrollRestore({ base: '/daily', scroller, ready: () => !dailyQuery.isPending.value })
const records = computed(() => (info.value ? recordsOf(info.value) : new Map()))
const weeks = computed(() => monthRows(now.value, records.value))
const streak = computed(() => currentStreak(now.value, records.value))
const todaySigned = computed(() => records.value.get(now.value.getDate())?.signed === true)
const progress = computed(() => (info.value ? cycleProgress(info.value.currentProgress) : 0))
const title = computed(() => {
  const month = now.value.getMonth() + 1
  const cleaned = info.value ? cleanEventName(info.value.eventName, month) : null
  return cleaned ? `${month}月 · ${cleaned}` : `${month}月`
})

const busy = ref(false)

async function sign(): Promise<void> {
  const daily = info.value
  if (!daily || busy.value) return
  busy.value = true
  try {
    const result = await commands.dailyCheck(userId.value, daily.dailyId)
    await queryClient.invalidateQueries({ queryKey: ['daily', userId.value] })
    toast(result.msg || '签到成功', 'success')
  } catch (error) {
    toastError(error)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <PageShell title="每日签到">
    <div ref="scroller" class="flex-1 overflow-y-auto px-4 pb-8">
      <AsyncState :pending="dailyQuery.isPending.value" :error="dailyQuery.error.value" @retry="dailyQuery.refetch()">
        <div v-if="info" class="pt-2">
          <p class="text-base font-medium">{{ title }}</p>
          <p class="mt-1 text-xs text-muted">已连续签到 {{ streak }} 天</p>

          <div class="mt-5">
            <div class="grid grid-cols-7">
              <span v-for="label in weekdays" :key="label" class="py-1 text-center text-[11px] text-muted">{{
                label
              }}</span>
            </div>
            <div v-for="(week, row) in weeks" :key="row" class="grid grid-cols-7">
              <div
                v-for="(cell, column) in week"
                :key="column"
                class="relative m-0.5 grid aspect-square place-items-center rounded-lg text-xs"
                :class="cell.signed ? 'bg-surface-2' : cell.today ? 'border border-primary text-primary' : 'text-fg'"
              >
                <template v-if="cell.day !== null">
                  {{ cell.day }}
                  <Check v-if="cell.signed" :size="11" class="absolute top-0.5 left-0.5 text-primary" />
                </template>
              </div>
            </div>
          </div>

          <div class="mt-6 rounded-2xl bg-surface p-4">
            <div class="flex justify-between text-sm font-medium">
              <span>本轮连续签到</span>
              <span class="text-xs text-muted">{{ progress }}/7</span>
            </div>
            <div class="mt-2 h-2 overflow-hidden rounded-full bg-surface-2">
              <div class="h-full rounded-full bg-primary" :style="{ width: `${(progress / 7) * 100}%` }" />
            </div>
            <div class="mt-4 flex justify-between text-xs text-muted">
              <span class="text-fg">3 天奖励</span>
              <span>{{ info.threeDaysCoin }} 金币 · {{ info.threeDaysExp }} 经验</span>
            </div>
            <div class="mt-2 flex justify-between text-xs text-muted">
              <span class="text-fg">7 天奖励</span>
              <span>{{ info.sevenDaysCoin }} 金币 · {{ info.sevenDaysExp }} 经验</span>
            </div>
          </div>

          <button class="btn btn-primary mt-6 w-full" :disabled="todaySigned || busy" @click="sign">
            {{ todaySigned ? '今日已签到' : busy ? '签到中…' : '签到' }}
          </button>
        </div>
      </AsyncState>
    </div>
  </PageShell>
</template>
