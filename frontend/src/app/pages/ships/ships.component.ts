import { Component } from '@angular/core';
import { EntityConfig, EntityListComponent } from '../../components/entity-list/entity-list.component';
import { NewShip, Ship, ShipService } from '../../services/ship.service';

@Component({
  selector: 'app-ships',
  standalone: true,
  imports: [EntityListComponent],
  template: `
    <app-entity-list [config]="config"></app-entity-list>
  `
})
export class ShipsComponent {
  config: EntityConfig<Ship, NewShip> = {
    title: 'Ship',
    getItems: () => this.shipService.getShips(),
    createItem: (item) => this.shipService.createShip(item),
    deleteItem: (id) => this.shipService.deleteShip(id),
    getId: (item) => item.id,
    getDisplayFields: (item) => [
      { label: 'Name', value: item.name },
      { label: 'Nationality', value: item.nationality },
      { label: 'Size', value: item.size },
      { label: 'Type', value: item.type }
    ],
    getFormFields: () => [
      { key: 'name', label: 'Name', type: 'text', required: true, placeholder: 'Enter ship name' },
      { key: 'nationality', label: 'Nationality', type: 'text', required: true, placeholder: 'Enter nationality' },
      { key: 'size', label: 'Size', type: 'number', required: true, placeholder: 'Enter size' },
      { 
        key: 'type', 
        label: 'Type', 
        type: 'enum', 
        required: true,
        enumOptions: ['STANDARD', 'PASSENGERS', 'MOS']
      }
    ],
    createNewItem: (formData) => ({
      name: formData['name'],
      nationality: formData['nationality'],
      size: Number(formData['size']),
      type: formData['type']
    })
  };

  constructor(private shipService: ShipService) {}
}
