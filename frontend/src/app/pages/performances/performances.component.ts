import { Component } from '@angular/core';
import { EntityListComponent, EntityConfig } from '../../components/entity-list/entity-list.component';
import { PerformanceService, Performance, NewPerformance } from '../../services/performance.service';
import { SectionService } from '../../services/section.service';
import { ActivityService } from '../../services/activity.service';

@Component({
  selector: 'app-performances',
  standalone: true,
  imports: [EntityListComponent],
  template: `
    <app-entity-list [config]="config"></app-entity-list>
  `
})
export class PerformancesComponent {
  config: EntityConfig<Performance, NewPerformance> = {
    title: 'Performance',
    getItems: () => this.performanceService.getPerformances(),
    createItem: (item) => this.performanceService.createPerformance(item),
    deleteItem: (id) => this.performanceService.deletePerformance(id),
    getId: (item) => item.id,
    getDisplayFields: (item) => [
      { 
        label: 'Section', 
        value: item.id_section,
        resolveValue: async (sectionId: number) => {
          const sections = await this.sectionService.getSections();
          const section = sections.find(s => s.id === sectionId);
          return section ? `Section #${section.id} - ${section.type}` : `Section #${sectionId}`;
        }
      },
      { 
        label: 'Activity', 
        value: item.id_activity,
        resolveValue: async (activityId: number | undefined) => {
          if (!activityId) return undefined;
          const activities = await this.activityService.getActivities();
          const activity = activities.find(a => a.id === activityId);
          return activity ? activity.name : activityId;
        }
      },
      { label: 'Missing', value: item.missing },
      { label: 'Title', value: item.title },
      { label: 'Price', value: item.price }
    ],
    getFormFields: () => [
      { 
        key: 'id_section', 
        label: 'Section', 
        type: 'select', 
        required: true,
        getOptions: async () => {
          const sections = await this.sectionService.getSections();
          return sections.map(s => ({ value: s.id, label: `Section #${s.id} - ${s.type}` }));
        }
      },
      { 
        key: 'id_activity', 
        label: 'Activity', 
        type: 'select',
        getOptions: async () => {
          const activities = await this.activityService.getActivities();
          return activities.map(a => ({ value: a.id, label: a.name }));
        }
      },
      { key: 'missing', label: 'Missing', type: 'boolean' },
      { key: 'title', label: 'Title', type: 'text', required: true, placeholder: 'Enter title' },
      { key: 'price', label: 'Price', type: 'number', required: true, placeholder: 'Enter price' }
    ],
    createNewItem: (formData) => ({
      id_section: Number(formData['id_section']),
      id_activity: formData['id_activity'] ? Number(formData['id_activity']) : undefined,
      missing: formData['missing'] || false,
      title: formData['title'],
      price: Number(formData['price'])
    })
  };

  constructor(
    private performanceService: PerformanceService,
    private sectionService: SectionService,
    private activityService: ActivityService
  ) {}
}
