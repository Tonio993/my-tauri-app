import { Component } from '@angular/core';
import { EntityListComponent, EntityConfig, SelectOption } from '../../components/entity-list/entity-list.component';
import { QuayService, Quay, NewQuay } from '../../services/quay.service';
import { PortService } from '../../services/port.service';

@Component({
  selector: 'app-quays',
  standalone: true,
  imports: [EntityListComponent],
  template: `
    <app-entity-list [config]="config"></app-entity-list>
  `
})
export class QuaysComponent {
  config: EntityConfig<Quay, NewQuay> = {
    title: 'Quay',
    getItems: () => this.quayService.getQuays(),
    createItem: (item) => this.quayService.createQuay(item),
    deleteItem: (id) => this.quayService.deleteQuay(id),
    getId: (item) => item.id,
    getDisplayFields: (item) => [
      { 
        label: 'Port', 
        value: item.id_port,
        resolveValue: async (portId: number) => {
          const ports = await this.portService.getPorts();
          const port = ports.find(p => p.id === portId);
          return port ? port.name : portId;
        }
      },
      { label: 'Name', value: item.name }
    ],
    getFormFields: () => [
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
      { key: 'name', label: 'Name', type: 'text', required: true, placeholder: 'Enter quay name' }
    ],
    createNewItem: (formData) => ({
      id_port: Number(formData['id_port']),
      name: formData['name']
    })
  };

  constructor(
    private quayService: QuayService,
    private portService: PortService
  ) {}
}
