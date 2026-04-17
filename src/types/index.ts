export interface FileItem {
  id: string
  path: string
  name: string
  size: number
  modified: string
  status: 'pending' | 'done' | 'error'
}

export interface RenameRule {
  rule_type: string
  params: Record<string, string>
}

export interface RenameFile {
  id: string
  path: string
  original_name: string
  new_name: string
  size: number
  modified: string
  status: string
}

export interface ExtractedItem {
  value: string
  source_file: string
}

export interface TextProcessResult {
  file: string
  success: boolean
  message: string
  encoding?: string
  data?: ExtractedItem[]
}

export interface ExcelProcessResult {
  file: string
  success: boolean
  message: string
  row_count?: number
  sheet_count?: number
}

export interface ImageInfo {
  path: string
  width: number
  height: number
  format: string
  size: number
}

export interface ImageProcessResult {
  file: string
  success: boolean
  message: string
}

export interface OrganizeResult {
  file: string
  success: boolean
  message: string
  category?: string
  target?: string
}

export interface AppSettings {
  output_dir?: string
  theme: 'light' | 'dark' | 'system'
  version: string
  activation?: string
  license?: string
}

export interface MachineInfo {
  machine_code: string
  cpu_id: string
  disk_id: string
  board_id: string
}

export interface ActivationResult {
  success: boolean
  message: string
  version: string
  expiry?: string
  device_count?: number
}

export interface SystemInfo {
  cpu_model: string
  os_name: string
  os_version: string
}