<template>
  <div class="p-5 space-y-6">
    <PageHeader title="Deployment" subtitle="Production, SSL, nginx, supervisor" />
    <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
      <div class="bg-surface-white rounded-lg shadow p-4 space-y-3">
        <h3 class="font-medium">Production</h3>
        <p class="text-xs text-ink-gray-5">Enable/disable production (supervisor + nginx).</p>
        <div class="flex gap-2">
          <button class="px-4 py-2 bg-green-600 text-white rounded-md hover:bg-green-700" @click="run('production/enable', {})">Enable production</button>
          <button class="px-4 py-2 bg-red-600 text-white rounded-md hover:bg-red-700" @click="run('production/disable', {})">Disable production</button>
        </div>
      </div>
      <div class="bg-surface-white rounded-lg shadow p-4 space-y-3">
        <h3 class="font-medium">Restart</h3>
        <p class="text-xs text-ink-gray-5">Restart supervisor processes.</p>
        <button class="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700" @click="run('restart', {})">Restart</button>
      </div>
      <div class="bg-surface-white rounded-lg shadow p-4 space-y-3">
        <h3 class="font-medium">Nginx port</h3>
        <div class="flex gap-2">
          <FormControl label="Port" type="text" v-model="nginxPort" placeholder="80" class="flex-1" />
          <button class="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700" @click="run('nginx-port', { port: nginxPort })">Set</button>
        </div>
      </div>
      <div class="bg-surface-white rounded-lg shadow p-4 space-y-3">
        <h3 class="font-medium">URL root</h3>
        <div class="flex gap-2">
          <FormControl label="Site" type="text" v-model="urlSite" placeholder="site name" class="flex-1" />
          <FormControl label="URL root" type="text" v-model="urlRoot" placeholder="https://example.com" class="flex-1" />
          <button class="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700" @click="run('url-root', { site: urlSite, url: urlRoot })">Set</button>
        </div>
      </div>
      <div class="bg-surface-white rounded-lg shadow p-4 space-y-3">
        <h3 class="font-medium">SSL certificate</h3>
        <div class="space-y-2">
          <FormControl label="Site" type="text" v-model="ssl.site" placeholder="site name" />
          <FormControl label="Certificate path" type="text" v-model="ssl.certificate" placeholder="certificate path" />
          <FormControl label="Private key path" type="text" v-model="ssl.key" placeholder="private key path" />
          <button class="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700" @click="run('ssl', ssl)">Set SSL</button>
        </div>
      </div>
      <div class="bg-surface-white rounded-lg shadow p-4 space-y-3">
        <h3 class="font-medium">Renew Let's Encrypt</h3>
        <div class="space-y-2">
          <FormControl label="Site" type="text" v-model="renew.site" placeholder="site name" />
          <FormControl label="Email" type="text" v-model="renew.email" placeholder="email (optional)" />
          <button class="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700" @click="run('renew-letsencrypt', renew)">Renew</button>
        </div>
      </div>
      <div class="bg-surface-white rounded-lg shadow p-4 space-y-3">
        <h3 class="font-medium">Setup component</h3>
        <div class="flex gap-2">
          <FormControl
            label="Component"
            type="select"
            v-model="setupComp"
            :options="[
              { label: 'nginx', value: 'nginx' },
              { label: 'supervisor', value: 'supervisor' },
              { label: 'redis', value: 'redis' },
              { label: 'mariadb', value: 'mariadb' },
              { label: 'socketio', value: 'socketio' },
              { label: 'backups', value: 'backups' },
              { label: 'lets-encrypt', value: 'lets-encrypt' },
            ]"
            class="flex-1"
          />
          <button class="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700" @click="run('setup', { component: setupComp })">Run setup</button>
        </div>
      </div>
      <div class="bg-surface-white rounded-lg shadow p-4 space-y-3">
        <h3 class="font-medium">SocketIO</h3>
        <button class="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700" @click="run('socketio', {})">Start socketio</button>
      </div>
    </div>
    <div class="bg-surface-white rounded-lg shadow p-4">
      <h3 class="font-medium mb-2">Output</h3>
      <pre class="text-xs whitespace-pre-wrap font-mono max-h-96 overflow-auto">{{ output }}</pre>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import axios from 'axios'
import { Button, FormControl, PageHeader } from 'frappe-ui'

const output = ref('')
const nginxPort = ref('80')
const urlSite = ref('')
const urlRoot = ref('')
const ssl = ref({ site: '', certificate: '', key: '' })
const renew = ref({ site: '', email: '' })
const setupComp = ref('nginx')

async function run(path: string, body: any) {
  try {
    const { data } = await axios.post('/api/deploy/' + path, body)
    output.value = data.stdout || data.stderr || ''
  } catch (e: any) {
    output.value = e?.response?.data?.stderr || String(e)
  }
}
</script>
