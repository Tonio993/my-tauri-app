import { Component } from '@angular/core';
import { EntityListComponent, EntityConfig } from '../../components/entity-list/entity-list.component';
import { PortService, Port, NewPort } from '../../services/port.service';

@Component({
  selector: 'app-ports',
  standalone: true,
  imports: [EntityListComponent],
  template: `
    <app-entity-list [config]="config"></app-entity-list>
  `
})
export class PortsComponent {
  config: EntityConfig<Port, NewPort> = {
    title: 'Port',
    getItems: () => this.portService.getPorts(),
    createItem: (item) => this.portService.createPort(item),
    deleteItem: (id) => this.portService.deletePort(id),
    getId: (item) => item.id,
    getDisplayFields: (item) => [
      { label: 'Name', value: item.name }
    ],
    getFormFields: () => [
      { key: 'name', label: 'Name', type: 'text', required: true, placeholder: 'Enter port name' }
    ],
    createNewItem: (formData) => ({
      name: formData['name']
    })
  };

  constructor(private portService: PortService) {}
}
