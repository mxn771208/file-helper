<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useAppStore } from '../stores/app'
import type { AppSettings, MachineInfo, ActivationResult, SystemInfo } from '../types'

const appStore = useAppStore()

const settings = ref<AppSettings>({
  theme: 'system',
  version: '1.0.0',
})

const machineInfo = ref<MachineInfo | null>(null)
const systemInfo = ref<SystemInfo | null>(null)
const activationCode = ref('')
const activationResult = ref<ActivationResult | null>(null)
const isLoading = ref(false)

async function loadMachineCodeSimple() {
  isLoading.value = true
  try {
    const [m, s] = await Promise.all([
      invoke<MachineInfo>('get_machine_code'),
      invoke<SystemInfo>('get_system_info')
    ])
    machineInfo.value = m
    systemInfo.value = s
  } catch (e) {
    appStore.addLog(`获取机器码失败: ${e}`)
  } finally {
    isLoading.value = false
  }
}

const themes = [
  { value: 'light', label: '亮色' },
  { value: 'dark', label: '暗色' },
  { value: 'system', label: '跟随系统' },
]

async function loadSettings() {
  try {
    const result = await invoke<AppSettings>('get_app_settings')
    settings.value = result
    appStore.setSettings(result)
  } catch (e) {
    appStore.addLog(`加载设置失败: ${e}`)
  }
}

async function saveSettings() {
  try {
    await invoke('save_app_settings', { settings: settings.value })
    appStore.setSettings(settings.value)
    appStore.addLog('设置已保存')
  } catch (e) {
    appStore.addLog(`保存设置失败: ${e}`)
  }
}

async function activate() {
  console.log('activate clicked', activationCode.value, machineInfo.value)
  if (!activationCode.value || !machineInfo.value) {
    appStore.addLog('请输入激活码')
    return
  }

  isLoading.value = true
  try {
    const result = await invoke<ActivationResult>('check_license', {
      license: activationCode.value,
      machineCode: machineInfo.value.machine_code,
    })

    activationResult.value = result
    if (result.success) {
      const settings = await invoke<any>('get_app_settings')
      await invoke('save_app_settings', {
        settings: {
          ...settings,
          license: activationCode.value,
          version: result.version,
        }
      })
      appStore.isActivated = true
      appStore.currentVersion = result.version
      appStore.expiry = result.expiry || ''
      appStore.addLog(result.message)
    } else {
      appStore.addLog(result.message)
    }
  } catch (e) {
    console.log('activation error:', e)
    const errorResult: ActivationResult = {
      success: false,
      message: `激活失败: ${e}`,
      version: 'basic',
      expiry: undefined,
      device_count: undefined,
    }
    activationResult.value = errorResult
    appStore.addLog(`激活失败: ${e}`)
  } finally {
    isLoading.value = false
  }
}

function applyTheme(theme: string) {
  settings.value.theme = theme as any
  appStore.applyTheme(theme)
  invoke('save_app_settings', { settings: settings.value }).catch((e) => {
    appStore.addLog(`保存设置失败: ${e}`)
  })
}

onMounted(() => {
  loadSettings()
  loadMachineCodeSimple()
})
</script>

<template>
  <div class="settings-view">
    <div class="content-header">
      <h2>系统设置</h2>
    </div>

    <div class="content-body">
      <div class="settings-section">
        <div class="section-title">基本设置</div>

        <div class="form-group">
          <label class="form-label">主题</label>
          <el-radio-group v-model="settings.theme" @change="applyTheme">
            <el-radio v-for="t in themes" :key="t.value" :value="t.value">
              {{ t.label }}
            </el-radio>
          </el-radio-group>
        </div>

        <div class="action-bar">
          <el-button type="primary" @click="saveSettings">保存设置</el-button>
        </div>
      </div>

      <div class="settings-section">
        <div class="section-title">授权激活</div>

        <div class="form-group">
          <label class="form-label">当前版本</label>
          <div class="version-info">
            <el-tag :type="appStore.isActivated ? 'success' : 'info'">
              {{ appStore.isActivated ? '高级版' : '基础版' }}
            </el-tag>
            <span v-if="appStore.expiry" class="form-tip" style="margin-left: 12px;">
              （有效期至 {{ appStore.expiry }}）
            </span>
            <span v-if="!appStore.isActivated" class="form-tip" style="margin-left: 12px;">
              （仅支持基础功能，升级后解锁 Excel处理、图片处理）
            </span>
          </div>
        </div>

        <div class="form-group">
          <label class="form-label">机器码</label>
          <div class="machine-code" v-if="machineInfo">
            <span>{{ machineInfo.machine_code }}</span>
            <el-button size="small" @click="loadMachineCodeSimple" :loading="isLoading">刷新</el-button>
          </div>
          <p class="form-tip">1. 复制机器码发给客服获取激活码</p>
          <p class="form-tip">2. 输入激活码完成激活，升级高级版</p>
          <p class="form-tip" style="color: #909399;">基础版：批量重命名、文本处理、文件整理 | 高级版：全部功能</p>
        </div>

        <div class="form-group">
          <label class="form-label">激活码</label>
          <el-input
            v-model="activationCode"
            placeholder="请输入激活码"
            @keyup.enter="activate"
          />
        </div>

        <div class="action-bar">
          <el-button type="primary" @click="activate" :loading="isLoading">激活</el-button>
        </div>

        <div v-if="activationResult" class="activation-result">
          <el-alert
            :type="activationResult.success ? 'success' : 'error'"
            :title="activationResult.message"
            :closable="false"
          />
        </div>
      </div>

      <div class="settings-section">
        <div class="section-title">关于</div>

        <div v-if="systemInfo" class="system-info">
          <p><strong>运行主机信息</strong></p>
          <p>CPU: {{ systemInfo.cpu_model }}</p>
          <p>操作系统: {{ systemInfo.os_name }}</p>
          <p>系统版本: {{ systemInfo.os_version }}</p>
        </div>

        <div class="about-info">
          <p><strong>工具名称:文件批量处理工具</strong></p>
          <p>版本: {{ settings.version }}</p>
          <p class="copyright">© 2026 All Rights Reserved</p>
        </div>

        
      </div>
    </div>
  </div>
</template>

<style scoped>
.settings-view {
  display: flex;
  flex-direction: column;
  height: 100%;
}

.settings-section {
  background: var(--bg-secondary);
  border-radius: 8px;
  padding: 16px;
  margin-bottom: 24px;
}

.section-title {
  font-size: 16px;
  font-weight: 600;
  margin-bottom: 16px;
  padding-bottom: 8px;
  border-bottom: 1px solid var(--border);
}

.form-group {
  margin-bottom: 16px;
}

.form-label {
  display: block;
  margin-bottom: 8px;
  font-weight: 500;
}

.form-tip {
  font-size: 12px;
  color: var(--text-secondary);
  margin-top: 4px;
}

.action-bar {
  padding: 16px 0;
}

.version-info {
  display: flex;
  align-items: center;
  gap: 12px;
}

.machine-code {
  display: flex;
  align-items: center;
  gap: 12px;
  font-family: monospace;
  font-size: 16px;
  background: var(--bg-tertiary);
  padding: 8px 12px;
  border-radius: 4px;
}

.activation-result {
  margin-top: 16px;
}

.about-info {
  margin-top: 16px;
  line-height: 2;
}

.system-info {
  margin-top: 16px;
  padding-top: 16px;
  border-top: 1px solid var(--border);
  line-height: 1.8;
  color: var(--text-secondary);
}

.copyright {
  margin-top: 16px;
  color: var(--text-secondary);
}
</style>