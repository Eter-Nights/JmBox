import { useStorage } from '@vueuse/core'

/** 当前 API 线路；空串表示用后端默认。 */
export const apiHost = useStorage('jm.apiHost', '')
/** 当前图片源；空串表示用后端默认。 */
export const imageHost = useStorage('jm.imageHost', '')
/** 登录成功后自动签到。 */
export const autoCheckin = useStorage('jm.autoCheckin', false)
export const savedUsername = useStorage('jm.username', '')
export const savedPassword = useStorage('jm.password', '')
