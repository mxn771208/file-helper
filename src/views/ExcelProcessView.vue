<script setup lang="ts">
import { ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { open, save } from '@tauri-apps/plugin-dialog'
import { useAppStore } from '../stores/app'
import type { ExcelProcessResult } from '../types'

const appStore = useAppStore()

const files = ref<string[]>([])
const operation = ref('merge')
const inputFile = ref('')
const outputFile = ref('')
const outputDir = ref('')
const rowLimit = ref(1000)
const includeHeader = ref(true)
const toFormat = ref('csv')
const results = ref<ExcelProcessResult[]>([])
const previewData = ref<string[][]>([])

watch(operation, () => {
  files.value = []
  inputFile.value = ''
  outputFile.value = ''
  outputDir.value = ''
  results.value = []
  previewData.value = []
  appStore.clearLog()
})

const operations = [
  { value: 'merge', label: '合并Excel' },
  { value: 'split_sheet', label: '按Sheet拆分' },
  { value: 'split_rows', label: '按行数拆分' },
  { value: 'dedup', label: '删除重复行' },
  { value: 'convert', label: '格式转换' },
]

async function selectFiles() {
  const selected = await open({
    multiple: true,
    directory: false,
    filters: [{ name: 'Excel文件', extensions: ['xls', 'xlsx', 'csv'] }],
  })
  if (selected) {
    files.value = Array.isArray(selected) ? selected : [selected]
    appStore.addLog(`已选择 ${files.value.length} 个文件`)
  }
}

async function selectInputFile() {
  const selected = await open({
    multiple: false,
    directory: false,
    filters: [{ name: 'Excel文件', extensions: ['xls', 'xlsx', 'csv'] }],
  })
  if (selected && typeof selected === 'string') {
    inputFile.value = selected
    appStore.addLog(`已选择文件: ${selected}`)
  }
}

async function selectOutputDir() {
  const selected = await open({ multiple: false, directory: true })
  if (selected && typeof selected === 'string') {
    outputDir.value = selected
  }
}

async function selectOutputFile() {
  const selected = await save({
    filters: [{ name: 'Excel文件', extensions: ['xlsx', 'csv'] }],
  })
  if (selected) {
    outputFile.value = selected
  }
}

async function previewExcel() {
  if (!inputFile.value) {
    appStore.addLog('请先选择文件')
    return
  }
  
  try {
    previewData.value = await invoke<string[][]>('read_excel', { path: inputFile.value })
    appStore.addLog(`已加载 ${previewData.value.length} 行数据`)
  } catch (e) {
    appStore.addLog(`预览失败: ${e}`)
  }
}

async function executeOperation() {
  appStore.isProcessing = true
  results.value = []

  try {
    switch (operation.value) {
      case 'merge':
        if (files.value.length < 2 || !outputFile.value) {
          appStore.addLog('请选择至少2个文件并设置输出文件')
          return
        }
        appStore.addLog('开始合并...')
        appStore.addLog(`选中文件: ${JSON.stringify(files.value)}`)
        appStore.addLog(`输出文件: ${outputFile.value}`)
        const mergeResult = await invoke<ExcelProcessResult>('merge_excel', {
          files: files.value,
          outputPath: outputFile.value,
        })
        results.value = [mergeResult]
        appStore.addLog(mergeResult.message)
        break
        
      case 'split_sheet':
        if (!inputFile.value || !outputDir.value) {
          appStore.addLog('请选择文件和输出目录')
          return
        }
        results.value = await invoke<ExcelProcessResult[]>('split_excel', {
          inputPath: inputFile.value,
          outputDir: outputDir.value,
          splitType: 'sheet',
          value: null,
          sheetNames: null,
        })
        break
        
      case 'split_rows':
        if (!inputFile.value || !outputDir.value) {
          appStore.addLog('请选择文件和输出目录')
          return
        }
        results.value = await invoke<ExcelProcessResult[]>('split_excel', {
          inputPath: inputFile.value,
          outputDir: outputDir.value,
          splitType: 'rows',
          value: rowLimit.value,
          sheetNames: null,
          includeHeader: includeHeader.value,
        })
        break
        
      case 'dedup':
        if (!inputFile.value || !outputFile.value) {
          appStore.addLog('请选择输入文件和输出文件')
          return
        }
        results.value = [await invoke<ExcelProcessResult>('dedup_excel', {
          inputPath: inputFile.value,
          outputPath: outputFile.value,
        })]
        break
        
      case 'convert':
        if (!inputFile.value || !outputFile.value) {
          appStore.addLog('请选择输入文件和输出文件')
          return
        }
        let outputPath = outputFile.value
        if (!outputPath.endsWith('.' + toFormat.value)) {
          outputPath = outputPath + '.' + toFormat.value
        }
        results.value = [await invoke<ExcelProcessResult>('convert_excel', {
          inputPath: inputFile.value,
          outputPath: outputPath,
          format: toFormat.value,
        })]
        break
    }

    const successCount = results.value.filter(r => r.success).length
    appStore.addLog(`处理完成，成功 ${successCount} 个`)
  } catch (e) {
    appStore.addLog(`处理失败: ${e}`)
  } finally {
    appStore.isProcessing = false
  }
}
</script>

<template>
  <div class="excel-view">
    <div class="content-header">
      <h2>Excel批量处理</h2>
    </div>

    <div class="content-body">
      <el-radio-group v-model="operation" class="operation-group">
        <el-radio-button v-for="op in operations" :key="op.value" :value="op.value">
          {{ op.label }}
        </el-radio-button>
      </el-radio-group>

      <div class="config-area">
        <template v-if="operation === 'merge'">
          <div class="form-group">
            <label class="form-label">选择文件（多选）</label>
            <el-button type="primary" @click="selectFiles">选择文件</el-button>
            <span v-if="files.length > 0" class="file-count">已选择 {{ files.length }} 个</span>
          </div>
          <div class="form-group">
            <label class="form-label">输出文件</label>
            <el-input v-model="outputFile" placeholder="输出文件路径" readonly>
              <template #append>
                <el-button @click="selectOutputFile">选择</el-button>
              </template>
            </el-input>
          </div>
        </template>

        <template v-else>
          <div class="form-group">
            <label class="form-label">
              输入文件
              <span v-if="operation === 'split_rows'" style="color: #909399; font-weight: normal; font-size: 12px;">（仅处理第一个Sheet）</span>
            </label>
            <el-input v-model="inputFile" placeholder="选择要处理的文件" readonly>
              <template #append>
                <el-button @click="selectInputFile">选择</el-button>
              </template>
            </el-input>
            <el-button size="small" @click="previewExcel" v-if="inputFile">预览数据</el-button>
          </div>

          <template v-if="operation === 'split_sheet' || operation === 'split_rows'">
            <div class="form-group">
              <label class="form-label">输出目录</label>
              <el-input v-model="outputDir" placeholder="输出目录" readonly>
                <template #append>
                  <el-button @click="selectOutputDir">选择</el-button>
                </template>
              </el-input>
            </div>
            <div class="form-group" v-if="operation === 'split_rows'">
              <label class="form-label">每个文件行数</label>
              <el-input-number v-model="rowLimit" :min="1" :max="100000" />
            </div>
            <div class="form-group" v-if="operation === 'split_rows'">
              <el-checkbox v-model="includeHeader">每个文件包含标题行</el-checkbox>
            </div>
          </template>

          <template v-if="operation === 'dedup' || operation === 'convert'">
            <div class="form-group">
              <label class="form-label">输出文件</label>
              <el-input v-model="outputFile" placeholder="输出文件路径" readonly>
                <template #append>
                  <el-button @click="selectOutputFile">选择</el-button>
                </template>
              </el-input>
            </div>
            <div class="form-group" v-if="operation === 'convert'">
              <label class="form-label">目标格式</label>
              <el-select v-model="toFormat">
                <el-option value="xlsx" label="xlsx" />
                <el-option value="csv" label="csv" />
              </el-select>
            </div>
          </template>
        </template>
      </div>

      <div class="action-bar">
        <el-button type="primary" @click="executeOperation">执行</el-button>
      </div>

      <div v-if="previewData.length > 0" class="preview-area">
        <div class="preview-title">数据预览（前20行）</div>
        <el-table :data="previewData.slice(0, 20)" max-height="300" border>
          <el-table-column type="index" width="60" />
          <el-table-column v-for="(_, i) in previewData[0] || []" :key="i" :label="`列${i + 1}`" min-width="120">
            <template #default="{ row }">
              {{ row[i] }}
            </template>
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
          <el-table-column prop="row_count" label="行数" width="80" />
        </el-table>
      </div>
    </div>
  </div>
</template>

<style scoped>
.excel-view {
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

.preview-area,
.result-area {
  margin-top: 16px;
}

.preview-title,
.result-title {
  font-weight: 600;
  margin-bottom: 12px;
}
</style>