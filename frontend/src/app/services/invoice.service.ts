import { isPlatformBrowser } from '@angular/common';
import { Injectable, PLATFORM_ID, inject } from '@angular/core';

export interface Invoice {
  id: number;
  date: string;
  id_ship: number;
  id_client: number;
  id_company: number;
  id_port: number;
  id_quay?: number;
}

export interface NewInvoice {
  date: string;
  id_ship: number;
  id_client: number;
  id_company: number;
  id_port: number;
  id_quay?: number;
}

@Injectable({
  providedIn: 'root'
})
export class InvoiceService {
  private platformId = inject(PLATFORM_ID);
  private isBrowser = isPlatformBrowser(this.platformId);

  async getInvoices(): Promise<Invoice[]> {
    if (!this.isBrowser) return [];
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('get_invoices');
  }

  async createInvoice(invoice: NewInvoice): Promise<Invoice | null> {
    if (!this.isBrowser) return null;
    const { invoke } = await import('@tauri-apps/api/core');
    return await invoke('create_invoice', { invoice });
  }

  async deleteInvoice(id: number): Promise<void> {
    if (!this.isBrowser) return;
    const { invoke } = await import('@tauri-apps/api/core');
    await invoke('delete_invoice', { id });
  }
}
