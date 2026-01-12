import { isPlatformBrowser } from '@angular/common';
import { Injectable, PLATFORM_ID, inject } from '@angular/core';

export interface Section {
  id: number;
  id_invoice: number;
  type: string;
  discount: number;
}

export interface NewSection {
  id_invoice: number;
  type: string;
  discount: number;
}

@Injectable({
  providedIn: 'root'
})
export class SectionService {
  private platformId = inject(PLATFORM_ID);
  private isBrowser = isPlatformBrowser(this.platformId);

  async getSections(): Promise<Section[]> {
    if (!this.isBrowser) return [];
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_sections');
  }

  async createSection(section: NewSection): Promise<Section | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('create_section', { section });
  }

  async deleteSection(id: number): Promise<void> {
    if (!this.isBrowser) return;
    const { invoke } = await import('@tauri-apps/api/core');
    await invoke('delete_section', { id });
  }
}
