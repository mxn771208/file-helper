<script setup lang="ts">
import { ref, watch, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import { useAppStore } from '../stores/app'
import type { OrganizeResult } from '../types'

const appStore = useAppStore()

const files = ref<string[]>([])
const dirPath = ref('')
const operation = ref('classify')
const outputDir = ref('')
const useSubdirs = ref(true)
const dateFormat = ref('month')
const minSize = ref(0)
const results = ref<OrganizeResult[]>([])
const duplicates = ref<any[]>([])

const flattenDuplicates = computed(() => {
  const rows: any[] = []
  const fileNameMap = new Map<string, { paths: string[], sizes: number[] }>()
  
  duplicates.value.forEach((dup) => {
    dup.files.forEach((filePath: string) => {
      const fileName = filePath.split('/').pop() || filePath
      if (!fileNameMap.has(fileName)) {
        fileNameMap.set(fileName, { paths: [], sizes: [] })
      }
      const entry = fileNameMap.get(fileName)!
      entry.paths.push(filePath)
      entry.sizes.push(dup.size)
    })
  })
  
  fileNameMap.forEach(({ paths, sizes }, fileName) => {
    if (paths.length > 1) {
      paths.forEach((filePath, index) => {
        rows.push({
          fileName: index === 0 ? fileName : '',
          paths: filePath,
          size: sizes[index],
          isFirst: index === 0,
          totalFiles: paths.length
        })
      })
    }
  })
  
  return rows
})

watch(operation, () => {
  files.value = []
  dirPath.value = ''
  outputDir.value = ''
  results.value = []
  duplicates.value = []
  appStore.clearLog()
})

const operations = [
  { value: 'classify', label: '按后缀分类' },
  { value: 'date', label: '按日期归档' },
  { value: 'empty', label: '删除空文件夹' },
  { value: 'duplicate', label: '查找重复文件' },
]

const dateFormats = [
  { value: 'month', label: '按年月 (2026-04)' },
  { value: 'day', label: '按日期 (2026-04-10)' },
]

async function selectFiles() {
  const selected = await open({
    multiple: true,
    directory: false,
  })
  if (selected) {
    files.value = Array.isArray(selected) ? selected : [selected]
    appStore.addLog(`已选择 ${files.value.length} 个文件`)
  }
}

async function selectDir() {
  const selected = await open({ multiple: false, directory: true })
  if (selected && typeof selected === 'string') {
    dirPath.value = selected
    appStore.addLog(`已选择目录: ${selected}`)
  }
}

async function selectOutputDir() {
  const selected = await open({ multiple: false, directory: true })
  if (selected && typeof selected === 'string') {
    outputDir.value = selected
  }
}

async function executeOperation() {
  if (operation.value !== 'empty' && operation.value !== 'duplicate' && files.value.length === 0) {
    appStore.addLog('请先选择文件')
    return
  }

  appStore.isProcessing = true
  results.value = []

  try {
    switch (operation.value) {
      case 'classify':
        if (!outputDir.value) {
          appStore.addLog('请选择输出目录')
          return
        }
        results.value = await invoke<OrganizeResult[]>('classify_files', {
          files: files.value,
          outputDir: outputDir.value,
          useSubdirs: useSubdirs.value,
        })
        break

      case 'date':
        if (!outputDir.value) {
          appStore.addLog('请选择输出目录')
          return
        }
        results.value = await invoke<OrganizeResult[]>('organize_by_date', {
          files: files.value,
          outputDir: outputDir.value,
          dateFormat: dateFormat.value,
        })
        break

      case 'empty':
        if (!dirPath.value) {
          appStore.addLog('请选择目录')
          return
        }
        results.value = await invoke<OrganizeResult[]>('delete_empty_dirs', {
          dir: dirPath.value,
        })
        break

      case 'duplicate':
        if (!dirPath.value) {
          appStore.addLog('请选择目录')
          return
        }
        duplicates.value = await invoke<any[]>('find_duplicates', {
          dir: dirPath.value,
          minSize: minSize.value,
        })
        appStore.addLog(`找到 ${duplicates.value.length} 组重复文件`)
        break
    }

    if (operation.value !== 'duplicate') {
      const successCount = results.value.filter(r => r.success).length
      appStore.addLog(`完成，成功 ${successCount} 个`)
    }
  } catch (e) {
    appStore.addLog(`处理失败: ${e}`)
  } finally {
    appStore.isProcessing = false
  }
}

function formatSize(bytes: number): string {
  if (bytes === 0) return '0 B'
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i]
}

function spanMethod({ row, columnIndex }: any) {
  if (columnIndex === 0 || columnIndex === 2) {
    if (!row.isFirst) {
      return { rowspan: 0, colspan: 0 }
    }
    return { rowspan: row.totalFiles, colspan: 1 }
  }
}
</script>

<template>
  <div class="organize-view">
    <div class="content-header">
      <h2>文件整理</h2>
    </div>

    <div class="content-body">
      <el-radio-group v-model="operation" class="operation-group">
        <el-radio-button v-for="op in operations" :key="op.value" :value="op.value">
          {{ op.label }}
        </el-radio-button>
      </el-radio-group>

      <div class="config-area">
        <template v-if="operation === 'classify'">
          <div class="form-group">
            <label class="form-label">选择文件</label>
            <el-button type="primary" @click="selectFiles">选择文件</el-button>
            <span v-if="files.length > 0" class="file-count">已选择 {{ files.length }} 个</span>
          </div>
          <div class="form-group">
            <label class="form-label">输出目录</label>
            <el-input v-model="outputDir" placeholder="选择输出目录" readonly>
              <template #append>
                <el-button @click="selectOutputDir">选择</el-button>
              </template>
            </el-input>
          </div>
          <div class="form-group">
            <el-checkbox v-model="useSubdirs">创建子文件夹（按分类）</el-checkbox>
          </div>
        </template>

        <template v-if="operation === 'date'">
          <div class="form-group">
            <label class="form-label">选择文件</label>
            <el-button type="primary" @click="selectFiles">选择文件</el-button>
            <span v-if="files.length > 0" class="file-count">已选择 {{ files.length }} 个</span>
          </div>
          <div class="form-group">
            <label class="form-label">日期格式</label>
            <el-radio-group v-model="dateFormat">
              <el-radio v-for="f in dateFormats" :key="f.value" :value="f.value">
                {{ f.label }}
              </el-radio>
            </el-radio-group>
          </div>
          <div class="form-group">
            <label class="form-label">输出目录</label>
            <el-input v-model="outputDir" placeholder="选择输出目录" readonly>
              <template #append>
                <el-button @click="selectOutputDir">选择</el-button>
              </template>
            </el-input>
          </div>
        </template>

        <template v-if="operation === 'empty' || operation === 'duplicate'">
          <div class="form-group">
            <label class="form-label">选择目录</label>
            <el-input v-model="dirPath" placeholder="选择要处理的目录" readonly>
              <template #append>
                <el-button @click="selectDir">选择</el-button>
              </template>
            </el-input>
          </div>
          <div class="form-group" v-if="operation === 'duplicate'">
            <label class="form-label">最小文件大小</label>
            <el-input-number v-model="minSize" :min="0" />
          </div>
        </template>
      </div>

      <div class="action-bar">
        <el-button type="primary" @click="executeOperation">执行</el-button>
      </div>

      <div v-if="duplicates.length > 0" class="result-area">
        <div class="result-title">重复文件 ({{ duplicates.length }} 组)</div>
        <el-table :data="flattenDuplicates" max-height="400" :span-method="spanMethod">
          <el-table-column prop="fileName" label="文件名" width="150" />
          <el-table-column prop="paths" label="完整路径">
            <template #default="{ row }">
              <span style="font-size: 12px;">{{ row.paths }}</span>
            </template>
          </el-table-column>
          <el-table-column prop="size" label="大小" width="100">
            <template #default="{ row }">{{ row.isFirst ? formatSize(row.size) : '' }}</template>
          </el-table-column>
        </el-table>
      </div>

      <div v-if="results.length > 0" class="result-area">
        <el-table :data="results" max-height="300">
          <el-table-column prop="file" label="文件" show-overflow-tooltip />
          <el-table-column prop="success" label="状态" width="80">
            <template #default="{ row }">
              <el-tag :type="row.success ? 'success' : 'danger'">
                {{ row.success ? '成功' : '失败' }}
              </el-tag>
            </template>
          </el-table-column>
          <el-table-column prop="message" label="消息" />
          <el-table-column prop="category" label="分类" width="100" />
        </el-table>
      </div>
    </div>
  </div>
</template>

<style scoped>
.organize-view {
  display: flex;
  flex-direction: column;
  height: 100%;
}

.operation-group {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-bottom: 24px;
}

.config-area {
  background: var(--bg-secondary);
  border-radius: 8px;
  padding: 16px;
  margin-bottom: 16px;
}

.form-group {
  margin-bottom: 16px;
}

.form-label {
  display: block;
  margin-bottom: 8px;
  font-weight: 500;
}

.file-count {
  margin-left: 12px;
  color: var(--text-secondary);
}

.action-bar {
  padding: 16px 0;
}

.result-area {
  margin-top: 16px;
}

.result-title {
  font-weight: 600;
  margin-bottom: 12px;
}

.duplicate-group {
  border: 1px solid var(--border);
  border-radius: 4px;
  margin-bottom: 12px;
  overflow: hidden;
}

.dup-header {
  display: flex;
  gap: 12px;
  padding: 8px 12px;
  background: var(--bg-secondary);
  font-weight: 500;
}

.dup-size {
  color: var(--text-secondary);
}

.dup-hash {
  font-family: monospace;
  font-size: 12px;
  color: var(--text-secondary);
}

.dup-file {
  padding: 8px 12px;
  border-top: 1px solid var(--border);
  font-size: 12px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>