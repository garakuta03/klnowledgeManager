<template>
  <div class="space-y-2">
    <div v-for="resource in resources" :key="resource.id">
      <div
        :class="[
          'p-4 cursor-pointer hover:bg-gray-50 transition-colors border rounded-lg',
          selectedId === resource.id ? 'border-blue-500 bg-blue-50' : 'border-gray-200'
        ]"
        @click="$emit('select', resource.id)"
      >
        <div class="flex items-start justify-between">
          <div class="flex items-start gap-3 flex-1 min-w-0">
            <svg
              xmlns="http://www.w3.org/2000/svg"
              class="h-5 w-5 text-gray-400 mt-0.5 flex-shrink-0"
              fill="none"
              viewBox="0 0 24 24"
              stroke="currentColor"
            >
              <path
                stroke-linecap="round"
                stroke-linejoin="round"
                stroke-width="2"
                d="M7 21h10a2 2 0 002-2V9.414a1 1 0 00-.293-.707l-5.414-5.414A1 1 0 0012.586 3H7a2 2 0 00-2 2v14a2 2 0 002 2z"
              />
            </svg>
            <div class="flex-1 min-w-0">
              <p class="text-sm font-medium truncate">{{ resource.title }}</p>
              <p class="text-xs text-gray-500 mt-1">
                {{ formatDate(resource.created_at) }}
              </p>
              <div v-if="parseTags(resource.tags).length > 0" class="flex flex-wrap gap-1 mt-2">
                <span
                  v-for="tag in parseTags(resource.tags)"
                  :key="tag"
                  class="inline-flex items-center px-2 py-1 rounded-md text-xs bg-gray-100 text-gray-700"
                >
                  <svg
                    xmlns="http://www.w3.org/2000/svg"
                    class="h-3 w-3 mr-1"
                    fill="none"
                    viewBox="0 0 24 24"
                    stroke="currentColor"
                  >
                    <path
                      stroke-linecap="round"
                      stroke-linejoin="round"
                      stroke-width="2"
                      d="M7 7h.01M7 3h5c.512 0 1.024.195 1.414.586l7 7a2 2 0 010 2.828l-7 7a2 2 0 01-2.828 0l-7-7A1.994 1.994 0 013 12V7a4 4 0 014-4z"
                    />
                  </svg>
                  {{ tag }}
                </span>
              </div>
            </div>
          </div>
          <button
            class="p-1 hover:bg-gray-200 rounded"
            @click.stop="$emit('delete', resource.id)"
          >
            <svg
              xmlns="http://www.w3.org/2000/svg"
              class="h-4 w-4 text-gray-500"
              fill="none"
              viewBox="0 0 24 24"
              stroke="currentColor"
            >
              <path
                stroke-linecap="round"
                stroke-linejoin="round"
                stroke-width="2"
                d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"
              />
            </svg>
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { Resource } from '../types';

defineProps<{
  resources: Resource[];
  selectedId?: string;
}>();

defineEmits<{
  select: [id: string];
  delete: [id: string];
}>();

const parseTags = (tagsJson: string): string[] => {
  try {
    return JSON.parse(tagsJson);
  } catch {
    return [];
  }
};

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
</script>
