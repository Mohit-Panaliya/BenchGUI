import { createApp } from 'vue'
import { createRouter, createWebHistory } from 'vue-router'
import { FrappeUI } from 'frappe-ui'
import App from './App.vue'
import './style.css'
import 'frappe-ui/style.css'

const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/', redirect: '/dashboard' },
    { path: '/dashboard', component: () => import('./pages/Dashboard.vue') },
    { path: '/sites', component: () => import('./pages/Sites.vue') },
    { path: '/sites/:name', component: () => import('./pages/SiteDetail.vue') },
    { path: '/apps', component: () => import('./pages/Apps.vue') },
    { path: '/command', component: () => import('./pages/CommandRunner.vue') },
    { path: '/deployment', component: () => import('./pages/Deployment.vue') },
  ],
})

const app = createApp(App)
app.use(router)
app.use(FrappeUI)
app.mount('#app')
