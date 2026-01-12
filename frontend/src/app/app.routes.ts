import { Routes } from '@angular/router';

export const routes: Routes = [
  {
    path: '',
    redirectTo: '/items',
    pathMatch: 'full'
  },
  {
    path: 'items',
    loadComponent: () => import('./pages/items/items.component').then(m => m.ItemsComponent)
  },
  {
    path: 'ports',
    loadComponent: () => import('./pages/ports/ports.component').then(m => m.PortsComponent)
  },
  {
    path: 'quays',
    loadComponent: () => import('./pages/quays/quays.component').then(m => m.QuaysComponent)
  },
  {
    path: 'goods',
    loadComponent: () => import('./pages/goods/goods.component').then(m => m.GoodsComponent)
  },
  {
    path: 'activities',
    loadComponent: () => import('./pages/activities/activities.component').then(m => m.ActivitiesComponent)
  },
  {
    path: 'ships',
    loadComponent: () => import('./pages/ships/ships.component').then(m => m.ShipsComponent)
  },
  {
    path: 'companies',
    loadComponent: () => import('./pages/companies/companies.component').then(m => m.CompaniesComponent)
  },
  {
    path: 'clients',
    loadComponent: () => import('./pages/clients/clients.component').then(m => m.ClientsComponent)
  },
  {
    path: 'invoices',
    loadComponent: () => import('./pages/invoices/invoices.component').then(m => m.InvoicesComponent)
  },
  {
    path: 'sections',
    loadComponent: () => import('./pages/sections/sections.component').then(m => m.SectionsComponent)
  },
  {
    path: 'performances',
    loadComponent: () => import('./pages/performances/performances.component').then(m => m.PerformancesComponent)
  },
  {
    path: 'transports',
    loadComponent: () => import('./pages/transports/transports.component').then(m => m.TransportsComponent)
  }
];
