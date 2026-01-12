import { Component } from '@angular/core';
import { EntityListComponent, EntityConfig } from '../../components/entity-list/entity-list.component';
import { ActivityService, Activity, NewActivity } from '../../services/activity.service';

@Component({
  selector: 'app-activities',
  standalone: true,
  imports: [EntityListComponent],
  template: `
    <app-entity-list [config]="config"></app-entity-list>
  `
})
export class ActivitiesComponent {
  config: EntityConfig<Activity, NewActivity> = {
    title: 'Activity',
    getItems: () => this.activityService.getActivities(),
    createItem: (item) => this.activityService.createActivity(item),
    deleteItem: (id) => this.activityService.deleteActivity(id),
    getId: (item) => item.id,
    getDisplayFields: (item) => [
      { label: 'Name', value: item.name },
      { label: 'Performance Factor', value: item.performance_factor }
    ],
    getFormFields: () => [
      { key: 'name', label: 'Name', type: 'text', required: true, placeholder: 'Enter activity name' },
      { key: 'performance_factor', label: 'Performance Factor', type: 'number', required: true, placeholder: 'Enter performance factor' }
    ],
    createNewItem: (formData) => ({
      name: formData['name'],
      performance_factor: Number(formData['performance_factor'])
    })
  };

  constructor(private activityService: ActivityService) {}
}
