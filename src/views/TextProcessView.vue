<script setup lang="ts">
import { ref, onMounted, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { open, save } from '@tauri-apps/plugin-dialog'
import { useAppStore } from '../stores/app'
import type { TextProcessResult, ExtractedItem } from '../types'

const appStore = useAppStore()

const files = ref<string[]>([])
const operation = ref('replace')
const searchText = ref('')
const replaceText = ref('')
const keywordText = ref('')
const toEncoding = ref('GBK')
const encodings = ref<string[]>([])
const dataType = ref('phone')
const detectedEncoding = ref('')
const outputDir = ref('')
const results = ref<TextProcessResult[]>([])
const extractedData = ref<ExtractedItem[]>([])

const operations = [
  { value: 'replace', label: '批量替换' },
  { value: 'empty', label: '删除空行' },
  { value: 'keyword', label: '删除关键词行' },
  { value: 'encoding', label: '编码转换' },
  { value: 'merge', label: '合并文件' },
  { value: 'extract', label: '提取数据' },
]

const dataTypes = [
  { value: 'phone', label: '手机号' },
  { value: 'email', label: '邮箱' },
  { value: 'url', label: 'URL' },
]

onMounted(async () => {
  try {
    encodings.value = await invoke<string[]>('get_available_encodings')
  } catch (e) {
    encodings.value = ['UTF-8', 'GBK', 'GB2312', 'BIG5', 'SHIFT_JIS']
  }
})

watch(operation, () => {
  results.value = []
  extractedData.value = []
  appStore.clearLog()
})

async function selectFiles() {
  const selected = await open({
    multiple: true,
    directory: false,
    filters: [{ name: '文本文件', extensions: ['txt', 'csv', 'json', 'xml', 'log', 'ini', 'md'] }],
  })
  if (selected) {
    files.value = Array.isArray(selected) ? selected : [selected]
    appStore.addLog(`已选择 ${files.value.length} 个文件`)
    if (operation.value === 'encoding' && files.value.length > 0) {
      try {
        detectedEncoding.value = await invoke<string>('detect_file_encoding', { file: files.value[0] })
      } catch {
        detectedEncoding.value = ''
      }
    }
  }
}

async function selectOutputDir() {
  const selected = await open({ multiple: false, directory: true })
  if (selected && typeof selected === 'string') {
    outputDir.value = selected
  }
}

async function exportExtractedData() {
  let outPath = await save({ filters: [{ name: 'CSV文件', extensions: ['csv'] }] })
  if (outPath) {
    if (!outPath.toLowerCase().endsWith('.csv')) {
      outPath = outPath + '.csv'
    }
    try {
      const csvContent = 'data:text/csv;charset=utf-8,\uFEFF' + '提取内容,来源文件\n' + 
        extractedData.value.map(item => `"${item.value.replace(/"/g, '""')}","${item.source_file.replace(/"/g, '""')}"`).join('\n')
      const encoded = new TextEncoder().encode(csvContent)
      await invoke('write_csv_file', { path: outPath, content: Array.from(encoded) })
      appStore.addLog(`导出成功: ${outPath}`)
    } catch (e) {
      appStore.addLog(`导出失败: ${e}`)
    }
  }
}

async function executeOperation() {
  if (files.value.length === 0) {
    appStore.addLog('请先选择文件')
    return
  }

  appStore.isProcessing = true
  results.value = []

  try {
    switch (operation.value) {
      case 'replace':
        results.value = await invoke<TextProcessResult[]>('batch_replace', {
          files: files.value,
          search: searchText.value,
          replace: replaceText.value,
          outputDir: outputDir.value || null,
        })
        break
      case 'empty':
        results.value = await invoke<TextProcessResult[]>('delete_empty_lines', {
          files: files.value,
          outputDir: outputDir.value || null,
        })
        break
      case 'keyword': {
        const keywords = keywordText.value.split(',').map(k => k.trim()).filter(k => k)
        if (keywords.length === 0) {
          appStore.addLog('请输入关键词')
          break
        }
        results.value = await invoke<TextProcessResult[]>('delete_keyword_lines', {
          files: files.value,
          keywords,
          outputDir: outputDir.value || null,
        })
        break
      }
      case 'encoding':
        results.value = await invoke<TextProcessResult[]>('convert_encoding', {
          files: files.value,
          toEncoding: toEncoding.value,
          outputDir: outputDir.value || null,
        })
        break
      case 'merge': {
        const outPath = await save({ filters: [{ name: '文本文件', extensions: ['txt'] }] })
        if (outPath) {
          const result = await invoke<TextProcessResult>('merge_files', {
            files: files.value,
            outputPath: outPath,
          })
          results.value = [result]
        }
        break
      }
      case 'extract': {
        const extractedResults = await invoke<TextProcessResult[]>('extract_data', {
          files: files.value,
          dataType: dataType.value,
        })
        results.value = extractedResults
        extractedData.value = extractedResults.flatMap(r => r.data || [])
        break
      }
    }

    const successCount = results.value.filter(r => r.success).length
    appStore.addLog(`处理完成，成��� ${successCount} 个，失败 ${results.value.length - successCount} 个`)
  } catch (e) {
    appStore.addLog(`处理失败: ${e}`)
  } finally {
    appStore.isProcessing = false
  }
}
</script>

<template>
  <div class="text-view">
    <div class="content-header">
      <h2>文本/CSV处理</h2>
    </div>

    <div class="content-body">
      <div class="file-select-area">
        <el-button type="primary" @click="selectFiles">选择文件</el-button>
        <span v-if="files.length > 0" class="file-count">已选择 {{ files.length }} 个文件</span>
      </div>

      <el-radio-group v-model="operation" class="operation-group">
        <el-radio-button v-for="op in operations" :key="op.value" :value="op.value">
          {{ op.label }}
        </el-radio-button>
      </el-radio-group>

      <div class="config-area">
        <template v-if="operation === 'replace'">
          <div class="form-group">
            <label class="form-label">查找内容</label>
            <el-input v-model="searchText" placeholder="原内容" />
          </div>
          <div class="form-group">
            <label class="form-label">替换为</label>
            <el-input v-model="replaceText" placeholder="新内容" />
          </div>
        </template>

        <template v-if="operation === 'keyword'">
          <div class="form-group">
            <label class="form-label">关键词（用逗号分隔多个）</label>
            <el-input v-model="keywordText" placeholder="关键词1,关键词2" />
          </div>
        </template>

        <template v-if="operation === 'encoding'">
          <div class="form-group" v-if="detectedEncoding">
            <label class="form-label">检测到原始编码</label>
            <el-input :model-value="detectedEncoding" disabled />
          </div>
          <div class="form-group">
            <label class="form-label">目标编码</label>
            <el-select v-model="toEncoding">
              <el-option v-for="e in encodings" :key="e" :value="e" :label="e" />
            </el-select>
          </div>
        </template>

        <template v-if="operation === 'extract'">
          <div class="form-group">
            <label class="form-label">数据类型(文件编码类型需要是utf-8,如果不是utf-8，需要编码转换成utf-8再提取)</label>
            <el-radio-group v-model="dataType">
              <el-radio v-for="t in dataTypes" :key="t.value" :value="t.value">
                {{ t.label }}
              </el-radio>
            </el-radio-group>
          </div>
        </template>

        <div class="form-group" v-if="operation !== 'merge' && operation !== 'extract'">
          <label class="form-label">输出目录</label>
          <el-input v-model="outputDir" placeholder="为空则在原目录" readonly>
            <template #append>
              <el-button @click="selectOutputDir">选择</el-button>
            </template>
          </el-input>
        </div>
      </div>

      <div class="action-bar">
        <el-button type="primary" :disabled="files.length === 0" @click="executeOperation">
          执行
        </el-button>
      </div>

      <div v-if="extractedData.length > 0" class="result-area">
        <div class="result-title">
          提取结果 ({{ extractedData.length }} 条)
          <el-button type="primary" size="small" @click="exportExtractedData">导出CSV</el-button>
        </div>
        <el-table :data="extractedData" max-height="300">
          <el-table-column prop="value" label="提取内容" />
          <el-table-column prop="source_file" label="来源文件" show-overflow-tooltip />
        </el-table>
      </div>

      <div v-if="results.length > 0" class="result-area">
        <el-table :data="results" max-height="300">
          <el-table-column prop="file" label="文件" show-overflow-tooltip />
          <el-table-column prop="encoding" label="编码" width="100" />
          <el-table-column prop="success" label="状态" width="80">
            <template #default="{ row }">
              <el-tag :type="row.success ? 'success' : 'danger'">
                {{ row.success ? '成功' : '失败' }}
              </el-tag>
            </template>
          </el-table-column>
          <el-table-column prop="message" label="消息" />
        </el-table>
      </div>
    </div>
  </div>
</template>

<style scoped>
.text-view {
  display: flex;
  flex-direction: column;
  height: 100%;
}

.file-select-area {
  display: flex;
  align-items: center;
  gap: 16px;
  margin-bottom: 24px;
}

.file-count {
  color: var(--text-secondary);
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

.extracted-list {
  max-height: 200px;
  overflow: auto;
  border: 1px solid var(--border);
  border-radius: 4px;
}

.extracted-item {
  padding: 8px 12px;
  border-bottom: 1px solid var(--border);
  font-family: monospace;
}

.extracted-item:last-child {
  border-bottom: none;
}
</style>