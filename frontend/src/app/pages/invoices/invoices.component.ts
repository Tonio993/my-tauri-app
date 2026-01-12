import { Component } from '@angular/core';
import { EntityListComponent, EntityConfig } from '../../components/entity-list/entity-list.component';
import { InvoiceService, Invoice, NewInvoice } from '../../services/invoice.service';
import { ShipService } from '../../services/ship.service';
import { ClientService } from '../../services/client.service';
import { CompanyService } from '../../services/company.service';
import { PortService } from '../../services/port.service';
import { QuayService } from '../../services/quay.service';

@Component({
  selector: 'app-invoices',
  standalone: true,
  imports: [EntityListComponent],
  template: `
    <app-entity-list [config]="config"></app-entity-list>
  `
})
export class InvoicesComponent {
  config: EntityConfig<Invoice, NewInvoice> = {
    title: 'Invoice',
    getItems: () => this.invoiceService.getInvoices(),
    createItem: (item) => this.invoiceService.createInvoice(item),
    deleteItem: (id) => this.invoiceService.deleteInvoice(id),
    getId: (item) => item.id,
    getDisplayFields: (item) => [
      { label: 'Date', value: item.date },
      { 
        label: 'Ship', 
        value: item.id_ship,
        resolveValue: async (shipId: number) => {
          const ships = await this.shipService.getShips();
          const ship = ships.find(s => s.id === shipId);
          return ship ? ship.name : shipId;
        }
      },
      { 
        label: 'Client', 
        value: item.id_client,
        resolveValue: async (clientId: number) => {
          const clients = await this.clientService.getClients();
          const client = clients.find(c => c.id === clientId);
          return client ? client.name : clientId;
        }
      },
      { 
        label: 'Company', 
        value: item.id_company,
        resolveValue: async (companyId: number) => {
          const companies = await this.companyService.getCompanies();
          const company = companies.find(c => c.id === companyId);
          return company ? company.name : companyId;
        }
      },
      { 
        label: 'Port', 
        value: item.id_port,
        resolveValue: async (portId: number) => {
          const ports = await this.portService.getPorts();
          const port = ports.find(p => p.id === portId);
          return port ? port.name : portId;
        }
      },
      { 
        label: 'Quay', 
        value: item.id_quay,
        resolveValue: async (quayId: number | undefined) => {
          if (!quayId) return undefined;
          const quays = await this.quayService.getQuays();
          const quay = quays.find(q => q.id === quayId);
          return quay ? quay.name : quayId;
        }
      }
    ],
    getFormFields: () => [
      { key: 'date', label: 'Date', type: 'date', required: true, placeholder: 'Select date' },
      { 
        key: 'id_ship', 
        label: 'Ship', 
        type: 'select', 
        required: true,
        getOptions: async () => {
          const ships = await this.shipService.getShips();
          return ships.map(s => ({ value: s.id, label: s.name }));
        }
      },
      { 
        key: 'id_client', 
        label: 'Client', 
        type: 'select', 
        required: true,
        getOptions: async () => {
          const clients = await this.clientService.getClients();
          return clients.map(c => ({ value: c.id, label: c.name }));
        }
      },
      { 
        key: 'id_company', 
        label: 'Company', 
        type: 'select', 
        required: true,
        getOptions: async () => {
          const companies = await this.companyService.getCompanies();
          return companies.map(c => ({ value: c.id, label: c.name }));
        }
      },
      { 
        key: 'id_port', 
        label: 'Port', 
        type: 'select', 
        required: true,
        getOptions: async () => {
          const ports = await this.portService.getPorts();
          return ports.map(p => ({ value: p.id, label: p.name }));
        }
      },
      { 
        key: 'id_quay', 
        label: 'Quay', 
        type: 'select',
        getOptions: async () => {
          const quays = await this.quayService.getQuays();
          return quays.map(q => ({ value: q.id, label: q.name }));
        }
      }
    ],
    createNewItem: (formData) => ({
      date: formData['date'],
      id_ship: Number(formData['id_ship']),
      id_client: Number(formData['id_client']),
      id_company: Number(formData['id_company']),
      id_port: Number(formData['id_port']),
      id_quay: formData['id_quay'] ? Number(formData['id_quay']) : undefined
    })
  };

  constructor(
    private invoiceService: InvoiceService,
    private shipService: ShipService,
    private clientService: ClientService,
    private companyService: CompanyService,
    private portService: PortService,
    private quayService: QuayService
  ) {}
}
