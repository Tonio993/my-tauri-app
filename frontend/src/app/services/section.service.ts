import { isPlatformBrowser } from '@angular/common';
import { Injectable, PLATFORM_ID, inject } from '@angular/core';
import { Section, NewSection, Performance, NewPerformance } from './invoice.service';

// Re-export types from invoice service for convenience
export type { Section, NewSection, Performance, NewPerformance };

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

  async getSectionById(id: number): Promise<Section | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_section_by_id', { id });
  }

  async createSection(section: NewSection): Promise<Section | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('create_section', { sectionData: section });
  }

  async deleteSection(id: number): Promise<void> {
    if (!this.isBrowser) return;
    const { invoke } = await import('@tauri-apps/api/core');
    await invoke('delete_section', { id });
  }
}
