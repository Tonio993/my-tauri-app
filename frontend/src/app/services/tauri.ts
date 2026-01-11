import { isPlatformBrowser } from '@angular/common';
import { Injectable, PLATFORM_ID, inject } from '@angular/core';

// Interface definition for Item
export interface Item {
  id: number;
  name: string;
  description?: string;
  created_at: string;
}

// Interface definition for NewItem
export interface NewItem {
  name: string;
  description?: string;
}

@Injectable({
  providedIn: 'root'
})
export class TauriService {
  private platformId = inject(PLATFORM_ID);
  private isBrowser = isPlatformBrowser(this.platformId);

  async getItems(): Promise<Item[]> {
    if (!this.isBrowser) return [];
    
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_items');
  }

  async createItem(item: NewItem): Promise<Item | null> {
    if (!this.isBrowser) return null;
    
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('create_item', { item });
  }

  async deleteItem(id: number): Promise<void> {
    if (!this.isBrowser) return;
    
    const { invoke } = await import('@tauri-apps/api/core');
    await invoke('delete_item', { id });
  }
}