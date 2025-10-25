<template>
  <div v-if="resource" class="h-full flex flex-col">
    <div class="p-4 border-b">
      <h2 class="text-lg font-semibold">{{ resource.title }}</h2>
      <p class="text-sm text-gray-500 mt-1">
        {{ formatDate(resource.created_at) }}
      </p>
    </div>

    <div class="flex-1 overflow-auto p-4">
      <div v-if="viewMode === 'markdown' && resource.markdown_content" class="prose max-w-none">
        <div v-html="renderedMarkdown"></div>
      </div>
      <div v-else class="whitespace-pre-wrap">
        {{ resource.extracted_text }}
      </div>
    </div>

    <div class="p-4 border-t flex gap-2">
      <button
        :class="[
          'px-4 py-2 rounded',
          viewMode === 'markdown' ? 'bg-blue-500 text-white' : 'bg-gray-200'
        ]"
        @click="viewMode = 'markdown'"
        :disabled="!resource.markdown_content"
      >
        Markdown
      </button>
      <button
        :class="[
          'px-4 py-2 rounded',
          viewMode === 'text' ? 'bg-blue-500 text-white' : 'bg-gray-200'
        ]"
        @click="viewMode = 'text'"
      >
        テキスト
      </button>
    </div>
  </div>
  <div v-else class="h-full flex items-center justify-center text-gray-400">
    <p>リソースを選択してください</p>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch } from 'vue';
import type { Resource } from '../types';

const props = defineProps<{
  resource?: Resource;
}>();

const viewMode = ref<'markdown' | 'text'>('markdown');

const renderedMarkdown = computed(() => {
  if (!props.resource?.markdown_content) return '';
  // 簡易的なMarkdownレンダリング（実際にはmarkdown-itを使用）
  return props.resource.markdown_content
    .replace(/\n/g, '<br>')
    .replace(/\*\*(.*?)\*\*/g, '<strong>$1</strong>')
    .replace(/\*(.*?)\*/g, '<em>$1</em>');
});

const formatDate = (dateString: string): string => {
  const date = new Date(dateString);
  return date.toLocaleDateString('ja-JP', {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
  });
};

watch(() => props.resource, (newResource) => {
  if (newResource?.markdown_content) {
    viewMode.value = 'markdown';
  } else {
    viewMode.value = 'text';
  }
});
</script>
