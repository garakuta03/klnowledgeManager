<script setup lang="ts">
import { onMounted } from 'vue';
import { useResources } from './composables/useResources';
import UploadZone from './components/UploadZone.vue';
import ResourceList from './components/ResourceList.vue';
import ResourceViewer from './components/ResourceViewer.vue';

const {
  resources,
  loading,
  selectedId,
  selectedResource,
  loadResources,
  uploadResource,
  deleteResource,
} = useResources();

onMounted(() => {
  loadResources();
});

const handleUpload = async (files: File[]) => {
  for (const file of files) {
    try {
      await uploadResource(file);
    } catch (error) {
      console.error('Upload failed:', error);
      alert(`アップロード失敗: ${file.name}`);
    }
  }
};

const handleDelete = async (id: string) => {
  if (confirm('本当に削除しますか？')) {
    try {
      await deleteResource(id);
    } catch (error) {
      console.error('Delete failed:', error);
      alert('削除に失敗しました');
    }
  }
};
</script>

<template>
  <div class="h-screen flex flex-col bg-gray-50">
    <header class="bg-white border-b px-6 py-4">
      <h1 class="text-2xl font-bold text-gray-800">ナレッジ管理システム</h1>
    </header>

    <div class="flex-1 flex overflow-hidden">
      <!-- サイドバー -->
      <div class="w-80 bg-white border-r flex flex-col">
        <div class="p-4">
          <UploadZone @upload="handleUpload" />
        </div>

        <div class="flex-1 overflow-auto p-4">
          <div v-if="loading" class="text-center text-gray-500">
            読み込み中...
          </div>
          <ResourceList
            v-else
            :resources="resources"
            :selected-id="selectedId"
            @select="(id) => selectedId = id"
            @delete="handleDelete"
          />
        </div>
      </div>

      <!-- メインコンテンツ -->
      <div class="flex-1 bg-white">
        <ResourceViewer :resource="selectedResource" />
      </div>
    </div>
  </div>
</template>