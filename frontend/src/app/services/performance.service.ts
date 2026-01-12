import { isPlatformBrowser } from '@angular/common';
import { Injectable, PLATFORM_ID, inject } from '@angular/core';

export interface Performance {
  id: number;
  id_section: number;
  id_activity?: number;
  missing: boolean;
  title: string;
  price: number;
}

export interface NewPerformance {
  id_section: number;
  id_activity?: number;
  missing: boolean;
  title: string;
  price: number;
}

@Injectable({
  providedIn: 'root'
})
export class PerformanceService {
  private platformId = inject(PLATFORM_ID);
  private isBrowser = isPlatformBrowser(this.platformId);

  async getPerformances(): Promise<Performance[]> {
    if (!this.isBrowser) return [];
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_performances');
  }

  async createPerformance(performance: NewPerformance): Promise<Performance | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('create_performance', { performance });
  }

  async deletePerformance(id: number): Promise<void> {
    if (!this.isBrowser) return;
    const { invoke } = await import('@tauri-apps/api/core');
    await invoke('delete_performance', { id });
  }
}
