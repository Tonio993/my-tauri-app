import { Component } from '@angular/core';
import { EntityListComponent, EntityConfig } from '../../components/entity-list/entity-list.component';
import { CompanyService, Company, NewCompany } from '../../services/company.service';

@Component({
  selector: 'app-companies',
  standalone: true,
  imports: [EntityListComponent],
  template: `
    <app-entity-list [config]="config"></app-entity-list>
  `
})
export class CompaniesComponent {
  config: EntityConfig<Company, NewCompany> = {
    title: 'Company',
    getItems: () => this.companyService.getCompanies(),
    createItem: (item) => this.companyService.createCompany(item),
    deleteItem: (id) => this.companyService.deleteCompany(id),
    getId: (item) => item.id,
    getDisplayFields: (item) => [
      { label: 'Name', value: item.name }
    ],
    getFormFields: () => [
      { key: 'name', label: 'Name', type: 'text', required: true, placeholder: 'Enter company name' }
    ],
    createNewItem: (formData) => ({
      name: formData['name']
    })
  };

  constructor(private companyService: CompanyService) {}
}
