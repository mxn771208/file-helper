<template>
  <div class="app-container">
    <aside class="sidebar">
      <div class="sidebar-header">
        <h1>文件批量处理</h1>
      </div>
      <nav class="sidebar-menu">
        <div
          v-for="item in getMenuItems()"
          :key="item.path"
          class="sidebar-menu-item"
          :class="{ active: route.path === item.path }"
          :style="{ opacity: item.disabled ? 0.5 : 1 }"
          @click="navigate(item.path)"
        >
          <el-icon :size="18">
            <component :is="getIcon(item.icon)" />
          </el-icon>
          <span>{{ item.name }}</span>
        </div>
      </nav>
    </aside>
    <main class="main-content">
      <router-view />
      <div class="content-footer">
        <div class="log-area">
          <span v-if="appStore.logMessages.length === 0">日志信息...</span>
          <span v-else v-for="(msg, i) in appStore.logMessages" :key="i">{{ msg }}
            <br /></span>
        </div>
        <div class="progress-info" v-if="appStore.isProcessing">
          <el-progress :percentage="appStore.progress" :width="80" type="circle" />
        </div>
      </div>
    </main>
  </div>
</template>

<script setup lang="ts">
import { onMounted, watch } from 'vue'
import { useRouter, useRoute } from 'vue-router'
import { ElMessage } from 'element-plus'
import { useAppStore } from './stores/app'
import { invoke } from '@tauri-apps/api/core'
import * as ElementPlusIcons from '@element-plus/icons-vue'

const router = useRouter()
const route = useRoute()
const appStore = useAppStore()

const allMenuItems = [
  { path: '/rename', name: '批量重命名', icon: 'Edit' },
  { path: '/text', name: '文本处理', icon: 'Document' },
  { path: '/excel', name: 'Excel处理', icon: 'Grid', premium: true },
  { path: '/image', name: '图片处理', icon: 'Picture', premium: true },
  { path: '/organize', name: '文件整理', icon: 'Folder' },
  { path: '/settings', name: '系统设置', icon: 'Setting' },
]

function getMenuItems() {
  return allMenuItems.map(item => ({
    ...item,
    disabled: item.premium && appStore.currentVersion !== 'premium'
  }))
}

function navigate(path: string) {
  const item = allMenuItems.find(item => item.path === path)
  console.log('clicked path:', path, 'isPremium:', item?.premium, 'version:', appStore.currentVersion)
  if (item?.premium && appStore.currentVersion !== 'premium') {
    ElMessage.warning('需要高级版本才能使用此功能，请先激活')
    router.push('/settings')
    return
  }
  router.push(path)
}

function getIcon(name: string) {
  return (ElementPlusIcons as any)[name] || ElementPlusIcons.Document
}

onMounted(async () => {
  try {
    const machineInfo = await invoke('get_machine_code')
    appStore.machineInfo = machineInfo as any
  } catch (e) {
    console.error('获取机器码失败:', e)
  }
  
  try {
    const settings = await invoke('get_app_settings')
    appStore.setSettings(settings as any)
  } catch (e) {
    console.error('加载设置失败:', e)
  }

  try {
    await appStore.verifyLicense()
  } catch (e) {
    console.error('验证许可失败:', e)
  }
  
  appStore.applyTheme(appStore.settings.theme)
})

watch(() => appStore.settings.theme, (newTheme) => {
  appStore.applyTheme(newTheme)
})
</script>

<style>
@import './styles/global.css';

.sidebar-menu-item.disabled {
  opacity: 0.5;
  cursor: not-allowed;
  pointer-events: none;
}
</style>