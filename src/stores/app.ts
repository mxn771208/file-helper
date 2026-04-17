import { defineStore } from 'pinia'
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { AppSettings, MachineInfo } from '../types'

export const useAppStore = defineStore('app', () => {
const settings = ref<AppSettings>({
  theme: 'system',
  version: '1.0.0',
  license: ''
})

  const currentVersion = ref<string>('basic')
  const isActivated = ref<boolean>(false)
  const expiry = ref<string>('')
  const machineInfo = ref<MachineInfo | null>(null)
  const logMessages = ref<string[]>([])
  const isProcessing = ref<boolean>(false)
  const progress = ref<number>(0)

  function addLog(message: string) {
    const time = new Date().toLocaleTimeString()
    logMessages.value.push(`[${time}] ${message}`)
    if (logMessages.value.length > 100) {
      logMessages.value.shift()
    }
  }

  function clearLog() {
    logMessages.value = []
  }

  function setSettings(newSettings: AppSettings) {
    settings.value = newSettings
    applyTheme(newSettings.theme)
  }

  function applyTheme(theme: string) {
    const html = document.documentElement
    if (theme === 'dark') {
      html.setAttribute('data-theme', 'dark')
    } else if (theme === 'light') {
      html.removeAttribute('data-theme')
    } else {
      const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches
      if (prefersDark) {
        html.setAttribute('data-theme', 'dark')
      } else {
        html.removeAttribute('data-theme')
      }
    }
  }

  async function verifyLicense() {
    try {
      const settings = await invoke<{ license: string }>('get_app_settings')
      if (settings.license && machineInfo.value) {
        const result = await invoke<{ success: boolean; version: string; expiry?: string }>('check_license', {
          license: settings.license,
          machineCode: machineInfo.value.machine_code,
        })
        if (result.success) {
          isActivated.value = true
          currentVersion.value = result.version
          expiry.value = result.expiry || ''
        } else {
          isActivated.value = false
          currentVersion.value = 'basic'
          expiry.value = result.expiry || ''
        }
      }
    } catch (e) {
      console.error('验证许可失败:', e)
    }
  }

  return {
    settings,
    currentVersion,
    isActivated,
    expiry,
    machineInfo,
    logMessages,
    isProcessing,
    progress,
    addLog,
    clearLog,
    setSettings,
    applyTheme,
    verifyLicense
  }
})