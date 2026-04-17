<script setup lang='ts'>
import { ref, watch, nextTick } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import { useAppStore } from '../stores/app'
import type { ImageProcessResult } from '../types'

const appStore = useAppStore()

const files = ref<string[]>([])
const operation = ref('compress')
const quality = ref(80)
const scale = ref(1)
const format = ref('jpg')
const watermarkText = ref('')
const watermarkPosition = ref('bottom-right')
const watermarkOpacity = ref(0.5)
const watermarkFontSize = ref(24)
const watermarkColor = ref('#ffffff')
const watermarkBold = ref(false)
const watermarkOffset = ref<number | undefined>(undefined)
const rotateAngle = ref(90)
const outputDir = ref('')
const results = ref<ImageProcessResult[]>([])
const isProcessing = ref(false)

watch(operation, () => {
  files.value = []
  outputDir.value = ''
  results.value = []
  appStore.clearLog()
})

const operations = [
  { value: 'compress', label: '压缩' },
  { value: 'resize', label: '缩放' },
  { value: 'convert', label: '格式转换' },
  { value: 'watermark', label: '水印' },
  { value: 'rotate', label: '旋转' },
]

const positions = [
  { value: 'top-left', label: '左上' },
  { value: 'top-right', label: '右上' },
  { value: 'bottom-left', label: '左下' },
  { value: 'bottom-right', label: '右下' },
  { value: 'center', label: '居中' },
]

const formats = ['jpg', 'png', 'webp', 'bmp']

async function selectFiles() {
  const selected = await open({
    multiple: true,
    directory: false,
    filters: [{ name: '图片文件', extensions: ['jpg', 'jpeg', 'png', 'webp', 'bmp', 'gif'] }],
  })
  if (selected) {
    const paths = Array.isArray(selected) ? selected : [selected]
    files.value = paths.map(p => typeof p === 'string' ? p.replace(/\\/g, '/') : p)
    appStore.addLog(`已选择 ${files.value.length} 个文件`)
  }
}

async function selectOutputDir() {
  const selected = await open({ multiple: false, directory: true })
  if (selected && typeof selected === 'string') {
    outputDir.value = selected.replace(/\\/g, '/')
  }
}

async function executeOperation() {
  if (files.value.length === 0) {
    appStore.addLog('请先选择文件')
    return
  }
  if (isProcessing.value) return

  isProcessing.value = true
  await new Promise(resolve => setTimeout(resolve, 50))
  await nextTick()
  appStore.isProcessing = true
  results.value = []

  try {
    switch (operation.value) {
      case 'compress':
        for (const file of files.value) {
          const outPath = getOutputPath(file)
          const result = await invoke<ImageProcessResult>('process_image', {
            inputPath: file,
            outputPath: outPath,
            operation: 'compress',
            quality: quality.value,
          })
          results.value.push(result)
        }
        break

      case 'resize':
        results.value = await invoke<ImageProcessResult[]>('batch_resize', {
          files: files.value,
          outputDir: outputDir.value,
          config: {
            width: null,
            height: null,
            scale: scale.value !== 1 ? scale.value : null,
            keep_aspect: true,
          },
        })
        break

      case 'convert':
        for (const file of files.value) {
          const outPath = getOutputPath(file, format.value)
          const result = await invoke<ImageProcessResult>('process_image', {
            inputPath: file,
            outputPath: outPath,
            operation: 'convert',
            quality: null,
          })
          results.value.push(result)
        }
        break

      case 'watermark':
        if (!watermarkText.value.trim()) {
          results.value = [{
            file: '',
            success: false,
            message: '请输入水印文字',
          }]
          appStore.addLog('水印功能：未输入水印文字')
          break
        }
        results.value = []
        for (const file of files.value) {
          try {
            const result = await addWatermarkFrontend(file, outputDir.value, {
              text: watermarkText.value,
              position: watermarkPosition.value,
              opacity: watermarkOpacity.value,
              fontSize: watermarkFontSize.value,
              color: watermarkColor.value,
              offset: watermarkOffset.value,
              bold: watermarkBold.value,
            })
            results.value.push(result)
          } catch (e) {
            results.value.push({
              file,
              success: false,
              message: String(e),
            })
          }
        }
        break

async function addWatermarkFrontend(
  filePath: string,
  outputDir: string,
  config: {
    text: string
    position: string
    opacity: number
    fontSize: number
    color: string
    offset?: number
    bold?: boolean
  }
): Promise<ImageProcessResult> {
  try {
    const imgData = await invoke<number[]>('read_file_binary', { path: filePath })
    const uint8Array = new Uint8Array(imgData)
    const blob = new Blob([uint8Array])
    const url = URL.createObjectURL(blob)
    
    const img = new Image()
    await new Promise<void>((resolve, reject) => {
      img.onload = () => resolve()
      img.onerror = reject
      img.src = url
    })
    
    const canvas = document.createElement('canvas')
    const ctx = canvas.getContext('2d')!
    canvas.width = img.width
    canvas.height = img.height
    ctx.drawImage(img, 0, 0)
    
    const margin = config.offset ?? 10
    ctx.globalAlpha = config.opacity
    const fontWeight = config.bold ? 'bold' : 'normal'
    ctx.font = `${fontWeight} ${config.fontSize}px "Microsoft YaHei", "Noto Sans SC", sans-serif`
    ctx.fillStyle = config.color
    
    const metrics = ctx.measureText(config.text)
    const textWidth = metrics.width
    const textHeight = config.fontSize
    
    let x = 0, y = 0
    switch (config.position) {
      case 'top-left':
        x = margin
        y = margin + textHeight
        break
      case 'top-right':
        x = canvas.width - textWidth - margin
        y = margin + textHeight
        break
      case 'bottom-left':
        x = margin
        y = canvas.height - margin
        break
      case 'bottom-right':
        x = canvas.width - textWidth - margin
        y = canvas.height - margin
        break
      case 'center':
        x = (canvas.width - textWidth) / 2
        y = (canvas.height + textHeight) / 2
        break
    }
    ctx.fillText(config.text, x, y)
    
    URL.revokeObjectURL(url)
    
    const fileName = filePath.split('/').pop() || 'output.png'
    const ext = fileName.split('.').pop()?.toLowerCase() || 'png'
    
    let mimeType = 'image/png'
    let outExt = ext
    if (ext === 'jpg' || ext === 'jpeg') {
      mimeType = 'image/jpeg'
    } else if (ext === 'png') {
      mimeType = 'image/png'
    } else {
      mimeType = 'image/png'
      outExt = 'png'
    }
    
    const outPath = outputDir 
      ? `${outputDir}/${fileName}`
      : filePath.replace(/\/[^/]+$/, `_watermark.${outExt}`)
    
    console.log('Watermark config:', config)
    console.log('Saving to:', outPath, 'format:', mimeType)
    
    return new Promise((resolve) => {
      canvas.toBlob(async (blob) => {
        if (!blob) {
          resolve({ file: filePath, success: false, message: '生成图片失败，可能是不支持的格式' })
          return
        }
        const arrayBuffer = await blob.arrayBuffer()
        const bytes = new Uint8Array(arrayBuffer)
        const data = Array.from(bytes)
        try {
          await invoke('save_image_data', { path: outPath, data })
          resolve({ file: filePath, success: true, message: '水印添加成功' })
        } catch (e) {
          resolve({ file: filePath, success: false, message: String(e) })
        }
      }, mimeType, 0.95)
    })
  } catch (e) {
    console.error('Watermark error:', e)
    return { file: filePath, success: false, message: String(e) }
  }
}

      case 'rotate':
        results.value = await invoke<ImageProcessResult[]>('batch_rotate', {
          files: files.value,
          outputDir: outputDir.value,
          config: {
            angle: rotateAngle.value,
          },
        })
        break
    }

    const successCount = results.value.filter(r => r.success).length
    appStore.addLog(`处理完成，成功 ${successCount} 个，失败 ${results.value.length - successCount} 个`)
  } catch (e) {
    appStore.addLog(`处理失败: ${e}`)
  } finally {
    isProcessing.value = false
    appStore.isProcessing = false
  }
}

function getOutputPath(file: string, newFormat?: string): string {
  const name = file.split('/').pop() || 'output'
  const ext = newFormat || name.split('.').pop()
  const base = name.replace(/\/.[^.]+$/, '')
  return outputDir.value ? `${outputDir.value}/${base}.${ext}` : file.replace(/\/.[^.]+$/, `_new.${ext}`)
}
</script>

<template>
  <div class='image-view'>
    <div class='content-header'>
      <h2>图片批量处理</h2>
    </div>

    <div class='content-body'>
      <div class='file-select-area'>
        <el-button type='primary' @click='selectFiles'>选择图片</el-button>
        <span v-if='files.length > 0' class='file-count'>已选择 {{ files.length }} 张图片</span>
      </div>

      <el-radio-group v-model='operation' class='operation-group'>
        <el-radio-button v-for='op in operations' :key='op.value' :value='op.value'>
          {{ op.label }}
        </el-radio-button>
      </el-radio-group>

      <div class='config-area'>
        <template v-if='operation == &apos;compress&apos;'>
          <div class='form-group'>
            <label class='form-label'>质量 (1-100)</label>
            <el-slider v-model='quality' :min='1' :max='100' show-input />
          </div>
        </template>

        <template v-if='operation == &apos;resize&apos;'>
          <div class='form-group'>
            <label class='form-label'>缩放比例 (0.1-4倍)</label>
            <el-input-number v-model='scale' :min='0.1' :max='4' :step='0.1' />
          </div>
        </template>

        <template v-if='operation == &apos;convert&apos;'>
          <div class='form-group'>
            <label class='form-label'>目标格式</label>
            <el-select v-model='format'>
              <el-option v-for='f in formats' :key='f' :value='f' :label='f.toUpperCase()' />
            </el-select>
          </div>
        </template>

        <template v-if='operation == &apos;watermark&apos;'>
          <div class='form-group'>
            <label class='form-label'>水印文字</label>
            <el-input v-model='watermarkText' placeholder='请输入水印文字' />
          </div>
          <div class='form-group'>
            <label class='form-label'>位置</label>
            <el-select v-model='watermarkPosition'>
              <el-option v-for='p in positions' :key='p.value' :value='p.value' :label='p.label' />
            </el-select>
          </div>
          <div class='form-group'>
            <label class='form-label'>位置边距</label>
            <el-input-number v-model='watermarkOffset' :min='0' :max='200' placeholder='默认10' />
          </div>
          <div class='form-group'>
            <label class='form-label'>颜色</label>
            <el-color-picker v-model='watermarkColor' />
          </div>
          <div class='form-group'>
            <label class='form-label'>透明度</label>
            <el-slider v-model='watermarkOpacity' :min='0.1' :max='1' :step='0.1' />
          </div>
          <div class='form-group'>
            <label class='form-label'>字号</label>
            <el-input-number v-model='watermarkFontSize' :min='12' :max='72' />
          </div>
          <div class='form-group'>
            <label class='form-label'>加粗</label>
            <el-checkbox v-model='watermarkBold' />
          </div>
        </template>

        <template v-if='operation == &apos;rotate&apos;'>
          <div class='form-group'>
            <label class='form-label'>旋转角度</label>
            <el-select v-model='rotateAngle'>
              <el-option :value='90' label='90°' />
              <el-option :value='180' label='180°' />
              <el-option :value='270' label='270°' />
            </el-select>
          </div>
        </template>

        <div class='form-group'>
          <label class='form-label'>输出目录</label>
          <el-input v-model='outputDir' placeholder='为空则在原目录' readonly>
            <template #append>
              <el-button @click='selectOutputDir'>选择</el-button>
            </template>
          </el-input>
        </div>
      </div>

      <div class='action-bar'>
        <el-button 
          type='primary' 
          :disabled='files.length === 0'
          @click='executeOperation'
        >
          {{ isProcessing ? '处理中' : '执行' }}
        </el-button>
      </div>

      <div v-if='results.length > 0' class='result-area'>
        <el-table :data='results' max-height='300'>
          <el-table-column prop='file' label='文件' show-overflow-tooltip />
          <el-table-column prop='success' label='状态' width='80'>
            <template #default='scope'>
              <el-tag>
                {{ scope.row.success ? '成功' : '失败' }}
              </el-tag>
            </template>
          </el-table-column>
          <el-table-column prop='message' label='消息' />
        </el-table>
      </div>
    </div>
  </div>
</template>

<style scoped>
.image-view {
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
</style>