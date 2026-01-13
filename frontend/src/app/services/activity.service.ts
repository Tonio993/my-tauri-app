import { isPlatformBrowser } from '@angular/common';
import { Injectable, PLATFORM_ID, inject } from '@angular/core';

export interface Activity {
  id: number;
  name: string;
  performance_factor: number;
}

export interface NewActivity {
  name: string;
  performance_factor: number;
}

@Injectable({
  providedIn: 'root'
})
export class ActivityService {
  private platformId = inject(PLATFORM_ID);
  private isBrowser = isPlatformBrowser(this.platformId);

  async getActivities(): Promise<Activity[]> {
    if (!this.isBrowser) return [];
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_activities');
  }

  async getActivityById(id: number): Promise<Activity | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_activity_by_id', { id });
  }

  async createActivity(activity: NewActivity): Promise<Activity | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('create_activity', { activity });
  }

  async deleteActivity(id: number): Promise<void> {
    if (!this.isBrowser) return;
    const { invoke } = await import('@tauri-apps/api/core');
    await invoke('delete_activity', { id });
  }
}
