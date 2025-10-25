export interface Resource {
  id: string;
  resource_type: ResourceType;
  title: string;
  encrypted_content: number[];
  iv: string;
  auth_tag: string;
  thumbnail: number[] | null;
  extracted_text: string;
  markdown_content: string | null;
  tags: string;  // JSON string
  metadata: string;  // JSON string
  created_at: string;
  updated_at: string;
}

export type ResourceType = 'pdf' | 'web_clip' | 'twitter_favorite' | 'deep_research' | 'note';

export interface PDFMetadata {
  filename: string;
  page_count?: number;
  file_size: number;
  document_type: string;
  date?: string;
  amount?: string;
  company?: string;
}

export interface LLMProvider {
  name: string;
  base_url: string;
  api_key?: string;
  model: string;
}
