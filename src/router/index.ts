import { createRouter, createWebHistory } from 'vue-router'
import { useAppStore } from '../stores/app'
import RenameView from '../views/RenameView.vue'
import TextProcessView from '../views/TextProcessView.vue'
import ExcelProcessView from '../views/ExcelProcessView.vue'
import ImageProcessView from '../views/ImageProcessView.vue'
import OrganizeView from '../views/OrganizeView.vue'
import SettingsView from '../views/SettingsView.vue'

const premiumRoutes = ['/excel', '/image']

const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/', redirect: '/rename' },
    { path: '/rename', name: 'rename', component: RenameView },
    { path: '/text', name: 'text', component: TextProcessView },
    { path: '/excel', name: 'excel', component: ExcelProcessView },
    { path: '/image', name: 'image', component: ImageProcessView },
    { path: '/organize', name: 'organize', component: OrganizeView },
    { path: '/settings', name: 'settings', component: SettingsView },
  ]
})

router.beforeEach((to, _from, next) => {
  const appStore = useAppStore()
  
  if (premiumRoutes.includes(to.path) && appStore.currentVersion !== 'premium') {
    appStore.addLog('需要高级版本才能使用此功能')
    next({ path: '/settings' })
  } else {
    next()
  }
})

export default router