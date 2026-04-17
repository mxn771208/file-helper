<script setup lang="ts">
import { ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import { useAppStore } from '../stores/app'
import type { RenameFile, RenameRule } from '../types'

const appStore = useAppStore()

const files = ref<RenameFile[]>([])
const selectedFiles = ref<string[]>([])
const ruleType = ref('prefix')
const ruleParams = ref({
  value: '',
  search: '',
  replace: '',
  start: 1,
  step: 1,
  digitCount: 3,
  numberMode: 'suffix',
  chars: ' ',
})
const outputDir = ref('')
const canUndo = ref(false)

const ruleTypes = [
  { value: 'prefix', label: '添加前缀' },
  { value: 'suffix', label: '添加后缀' },
  { value: 'replace', label: '替换文字' },
  { value: 'number', label: '自动编号' },
  { value: 'remove', label: '去除字符' },
]

const numberModes = [
  { value: 'replace', label: '替换文件名(保留扩展名)' },
  { value: 'replace_all', label: '替换整个文件名' },
  { value: 'suffix', label: '添加到后缀(扩展名之前)' },
  { value: 'prefix', label: '添加到前缀' },
]

function formatSize(bytes: number): string {
  if (bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i]
}

async function selectFiles() {
  const selected = await open({
    multiple: true,
    directory: false,
  })
  if (selected) {
    const paths = Array.isArray(selected) ? selected : [selected]
    await loadFiles(paths)
  }
}

async function selectFolder() {
  const selected = await open({
    multiple: false,
    directory: true,
  })
  if (selected && typeof selected === 'string') {
    await loadFiles([selected])
  }
}

async function loadFiles(paths: string[]) {
  const rule: RenameRule = {
    rule_type: ruleType.value,
    params: convertParams(),
  }
  
  try {
    const result = await invoke<RenameFile[]>('preview_rename', {
      files: paths,
      rule,
    })
    files.value = result
    selectedFiles.value = result.map(f => f.path)
    appStore.addLog(`已加载 ${result.length} 个文件`)
  } catch (e) {
    appStore.addLog(`加载文件失败: ${e}`)
  }
}

function convertParams(): Record<string, string> {
  const params: Record<string, string> = {}
  if (ruleType.value === 'prefix' || ruleType.value === 'suffix') {
    params.value = ruleParams.value.value
  } else if (ruleType.value === 'replace') {
    params.search = ruleParams.value.search
    params.replace = ruleParams.value.replace
  } else if (ruleType.value === 'number') {
    params.start = String(ruleParams.value.start)
    params.step = String(ruleParams.value.step)
    params.digitCount = String(ruleParams.value.digitCount)
    params.numberMode = ruleParams.value.numberMode
  } else if (ruleType.value === 'remove') {
    params.chars = ruleParams.value.chars
  }
  return params
}

async function previewRename() {
  if (selectedFiles.value.length === 0) {
    appStore.addLog('请先选择文件')
    return
  }
  
  const rule: RenameRule = {
    rule_type: ruleType.value,
    params: convertParams(),
  }
  
  try {
    const result = await invoke<RenameFile[]>('preview_rename', {
      files: selectedFiles.value,
      rule,
    })
    files.value = result
    appStore.addLog('预览已更新')
  } catch (e) {
    appStore.addLog(`预览失败: ${e}`)
  }
}

async function executeRename() {
  if (selectedFiles.value.length === 0) {
    appStore.addLog('请先选择文件')
    return
  }
  
  appStore.isProcessing = true
  appStore.progress = 0
  
  const rule: RenameRule = {
    rule_type: ruleType.value,
    params: convertParams(),
  }
  
  try {
    const result = await invoke<any[]>('rename_files', {
      files: selectedFiles.value,
      rule,
      outputDir: outputDir.value || null,
    })
    
    const successCount = result.filter((r: any) => r.success).length
    appStore.addLog(`重命名完成，成功 ${successCount} 个，失败 ${result.length - successCount} 个`)
    canUndo.value = successCount > 0
    files.value = []
    selectedFiles.value = []
  } catch (e) {
    appStore.addLog(`重命名失败: ${e}`)
  } finally {
    appStore.isProcessing = false
    appStore.progress = 100
  }
}

async function undoRename() {
  try {
    const result = await invoke<any[]>('undo_rename')
    const successCount = result.filter((r: any) => r.success).length
    appStore.addLog(`撤销完成，成功恢复 ${successCount} 个`)
    canUndo.value = false
  } catch (e) {
    appStore.addLog(`撤销失败: ${e}`)
  }
}

async function selectOutputDir() {
  const selected = await open({
    multiple: false,
    directory: true,
  })
  if (selected && typeof selected === 'string') {
    outputDir.value = selected
  }
}

watch(ruleType, () => {
  if (files.value.length > 0) {
    previewRename()
  }
})

watch(ruleParams, () => {
  if (files.value.length > 0) {
    previewRename()
  }
}, { deep: true })
</script>

<template>
  <div class="rename-view">
    <div class="content-header">
      <h2>批量重命名</h2>
    </div>
    
    <div class="content-body">
      <div class="rename-layout">
        <div class="file-panel">
          <div class="panel-header">
            <span>文件列表</span>
            <div class="panel-actions">
              <el-button size="small" @click="selectFiles">选择文件</el-button>
              <el-button size="small" @click="selectFolder">选择文件夹</el-button>
            </div>
          </div>
          
          <div
            class="drop-zone"
            v-if="files.length === 0"
            @click="selectFiles"
          >
            <el-icon :size="48"><Upload /></el-icon>
            <p>点击选择文件</p>
          </div>
          
          <div class="file-list" v-else>
            <el-table :data="files" max-height="400">
              <el-table-column type="selection" width="40" />
              <el-table-column prop="original_name" label="原文件名" min-width="200" show-overflow-tooltip />
              <el-table-column prop="new_name" label="新文件名" min-width="200" show-overflow-tooltip />
              <el-table-column prop="size" label="大小" width="100">
                <template #default="{ row }">
                  {{ formatSize(row.size) }}
                </template>
              </el-table-column>
              <el-table-column prop="status" label="状态" width="80">
                <template #default="{ row }">
                  <el-tag :type="row.status === 'done' ? 'success' : row.status === 'error' ? 'danger' : 'info'">
                    {{ row.status }}
                  </el-tag>
                </template>
              </el-table-column>
            </el-table>
          </div>
        </div>
        
        <div class="rule-panel">
          <div class="rule-panel-title">重命名规则</div>
          
          <el-radio-group v-model="ruleType" class="rule-type-group">
            <el-radio-button v-for="r in ruleTypes" :key="r.value" :value="r.value">
              {{ r.label }}
            </el-radio-button>
          </el-radio-group>
          
          <div class="rule-config">
            <div class="form-group" v-if="ruleType === 'prefix' || ruleType === 'suffix'">
              <label class="form-label">{{ ruleType === 'prefix' ? '前缀' : '后缀' }}</label>
              <el-input v-model="ruleParams.value" placeholder="请输入内容" />
            </div>
            
            <template v-if="ruleType === 'replace'">
              <div class="form-group">
                <label class="form-label">查找内容</label>
                <el-input v-model="ruleParams.search" placeholder="原内容" />
              </div>
              <div class="form-group">
                <label class="form-label">替换为</label>
                <el-input v-model="ruleParams.replace" placeholder="新内容" />
              </div>
            </template>
            
            <template v-if="ruleType === 'number'">
              <div class="form-group">
                <label class="form-label">编号位置</label>
                <el-select v-model="ruleParams.numberMode">
                  <el-option
                    v-for="m in numberModes"
                    :key="m.value"
                    :value="m.value"
                    :label="m.label"
                  />
                </el-select>
              </div>
              <div class="form-group">
                <label class="form-label">起始编号</label>
                <el-input-number v-model="ruleParams.start" :min="1" :step="1" />
              </div>
              <div class="form-group">
                <label class="form-label">编号增量</label>
                <el-input-number v-model="ruleParams.step" :min="1" :step="1" />
              </div>
              <div class="form-group">
                <label class="form-label">数字位数</label>
                <el-input-number v-model="ruleParams.digitCount" :min="1" :max="6" />
              </div>
            </template>
            
            <div class="form-group" v-if="ruleType === 'remove'">
              <label class="form-label">要去除的字符（连续输入）</label>
              <el-input v-model="ruleParams.chars" placeholder="如: 空格" />
            </div>
          </div>
          
          <div class="rule-panel-title" style="margin-top: 24px;">输出设置</div>
          
          <div class="form-group">
            <label class="form-label">输出目录</label>
            <el-input v-model="outputDir" placeholder="为空则在原目录" readonly>
              <template #append>
                <el-button @click="selectOutputDir">选择</el-button>
              </template>
            </el-input>
            <p class="form-tip">为空时直接重命名原文件</p>
          </div>
        </div>
      </div>
      
      <div class="action-bar">
        <el-button type="primary" :disabled="files.length === 0" @click="executeRename">
          执行重命名
        </el-button>
        <el-button :disabled="!canUndo" @click="undoRename">
          撤销
        </el-button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.rename-view {
  display: flex;
  flex-direction: column;
  height: 100%;
}

.rename-layout {
  display: grid;
  grid-template-columns: 1fr 320px;
  gap: 24px;
}

.file-panel,
.rule-panel {
  background: var(--bg-secondary);
  border-radius: 8px;
  padding: 16px;
}

.panel-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 16px;
  font-weight: 600;
}

.panel-actions {
  display: flex;
  gap: 8px;
}

.rule-type-group {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-bottom: 16px;
}

.rule-config {
  margin-top: 16px;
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
  display: flex;
  gap: 12px;
  padding: 16px 0;
}

.drop-zone {
  cursor: pointer;
}
</style>