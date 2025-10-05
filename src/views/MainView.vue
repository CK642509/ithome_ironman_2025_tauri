<script setup lang="ts">
import { ref, onMounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { resolveResource } from '@tauri-apps/api/path'
import { readTextFile } from '@tauri-apps/plugin-fs'

const greetMsg = ref("");
const name = ref("");
const greetName = ref("");
const appConfig = ref(null)
const configPath = ref("")

onMounted(async () => {
  try {
    // 解析資源檔案的實際路徑
    configPath.value = await resolveResource('../public/config.json')
    console.log('設定檔路徑：', configPath.value)
    
    // 讀取檔案內容
    const configData = await readTextFile(configPath.value)
    const config = JSON.parse(configData)
    
    console.log('載入的設定：', config)
    appConfig.value = config
  } catch (error) {
    console.error('無法載入設定檔：', error)
  }
})

async function greet() {
  // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
  greetMsg.value = await invoke("greet", { name: name.value });
  greetName.value = name.value;
}
</script>

<template>
  <main class="container">
    <h1>Welcome to Tauri + Vue</h1>

    <div class="row">
      <a href="https://vite.dev" target="_blank">
        <img src="/vite.svg" class="logo vite" alt="Vite logo" />
      </a>
      <a href="https://tauri.app" target="_blank">
        <img src="/tauri.svg" class="logo tauri" alt="Tauri logo" />
      </a>
      <a href="https://vuejs.org/" target="_blank">
        <img src="../assets/vue.svg" class="logo vue" alt="Vue logo" />
      </a>
    </div>
    <p>Click on the Tauri, Vite, and Vue logos to learn more.</p>

    <form class="row" @submit.prevent="greet">
      <input id="greet-input" v-model="name" placeholder="Enter a name..." />
      <button type="submit">Greet</button>
    </form>
    <p>{{ greetMsg }}</p>
    <p>{{ configPath }}</p>
    <p>{{ appConfig }}</p>
  </main>
</template>

<style scoped>
.logo.vite:hover {
  filter: drop-shadow(0 0 2em #747bff);
}

.logo.vue:hover {
  filter: drop-shadow(0 0 2em #249b73);
}
</style>
