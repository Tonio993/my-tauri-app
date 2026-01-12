import { Component } from '@angular/core';
import { EntityConfig, EntityListComponent } from '../../components/entity-list/entity-list.component';
import { Client, ClientService, NewClient } from '../../services/client.service';

@Component({
  selector: 'app-clients',
  standalone: true,
  imports: [EntityListComponent],
  template: `
    <app-entity-list [config]="config"></app-entity-list>
  `
})
export class ClientsComponent {
  config: EntityConfig<Client, NewClient> = {
    title: 'Client',
    getItems: () => this.clientService.getClients(),
    createItem: (item) => this.clientService.createClient(item),
    deleteItem: (id) => this.clientService.deleteClient(id),
    getId: (item) => item.id,
    getDisplayFields: (item) => [
      { label: 'Name', value: item.name },
      { label: 'Address', value: item.address },
      { label: 'City', value: item.city },
      { label: 'VAT', value: item.vat },
      { label: 'Unique Code', value: item.unique_code }
    ],
    getFormFields: () => [
      { key: 'name', label: 'Name', type: 'text', required: true, placeholder: 'Enter client name' },
      { key: 'address', label: 'Address', type: 'text', required: true, placeholder: 'Enter address' },
      { key: 'city', label: 'City', type: 'text', required: true, placeholder: 'Enter city' },
      { key: 'vat', label: 'VAT', type: 'text', required: true, placeholder: 'Enter VAT number' },
      { key: 'unique_code', label: 'Unique Code', type: 'text', required: true, placeholder: 'Enter unique code' }
    ],
    createNewItem: (formData) => ({
      name: formData['name'],
      address: formData['address'],
      city: formData['city'],
      vat: formData['vat'],
      unique_code: formData['unique_code']
    })
  };

  constructor(private clientService: ClientService) {}
}
