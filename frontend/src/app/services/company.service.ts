import { isPlatformBrowser } from '@angular/common';
import { Injectable, PLATFORM_ID, inject } from '@angular/core';

export interface Company {
  id: number;
  name: string;
}

export interface NewCompany {
  name: string;
}

@Injectable({
  providedIn: 'root'
})
export class CompanyService {
  private platformId = inject(PLATFORM_ID);
  private isBrowser = isPlatformBrowser(this.platformId);

  async getCompanies(): Promise<Company[]> {
    if (!this.isBrowser) return [];
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_companies');
  }

  async getCompanyById(id: number): Promise<Company | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_company_by_id', { id });
  }

  async createCompany(company: NewCompany): Promise<Company | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('create_company', { company });
  }

  async deleteCompany(id: number): Promise<void> {
    if (!this.isBrowser) return;
    const { invoke } = await import('@tauri-apps/api/core');
    await invoke('delete_company', { id });
  }
}
