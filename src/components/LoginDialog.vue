<script setup lang="ts">
import { ref, watch } from 'vue'

import Sheet from './Sheet.vue'
import { errorMessage } from '../utils/response'
import { savedPassword, savedUsername } from '../stores/settings'
import { loginVisible, signIn } from '../stores/session'

const username = ref('')
const password = ref('')
const busy = ref(false)
const error = ref('')

watch(loginVisible, (show) => {
  if (!show) return
  username.value = savedUsername.value
  password.value = savedPassword.value
  error.value = ''
})

async function submit(): Promise<void> {
  const name = username.value.trim()
  if (!name || !password.value || busy.value) return

  busy.value = true
  error.value = ''
  try {
    await signIn(name, password.value)
    loginVisible.value = false
  } catch (e) {
    error.value = errorMessage(e)
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <Sheet v-model="loginVisible" centered title="登录">
    <!-- 不加 form / placeholder / autocomplete，否则系统「密码保险箱」会当成凭据表单反复弹窗。 -->
    <div class="mt-2 flex flex-col gap-1.5">
      <div class="relative" :class="{ 'field-hint-account': !username }">
        <input v-model="username" class="field py-2 text-sm" enterkeyhint="next" @keyup.enter="submit" />
      </div>
      <div class="relative" :class="{ 'field-hint-password': !password }">
        <input
          v-model="password"
          class="field field-secret py-2 text-sm"
          spellcheck="false"
          enterkeyhint="go"
          @keyup.enter="submit"
        />
      </div>
      <p v-if="error" class="text-xs text-danger">{{ error }}</p>
      <div class="flex gap-2">
        <button class="btn btn-tint flex-1 py-2 text-sm" type="button" @click="loginVisible = false">取消</button>
        <button class="btn btn-primary flex-[1.5] py-2 text-sm" type="button" :disabled="busy" @click="submit">
          {{ busy ? '登录中…' : '登录' }}
        </button>
      </div>
    </div>
  </Sheet>
</template>
