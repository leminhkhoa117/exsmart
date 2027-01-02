import { NAV_ICONS } from './icons/navIcons.jsx';
import { ACTION_ICONS } from './icons/actionsIcons.jsx';
import { DOMAIN_ICONS } from './icons/domainIcons.jsx';

/** To?n b? icon sketchbook, g?p t? 3 nh?m ?? d? n?ng c?p & ki?m ch?ng ??c l?p. */
export const ICONS = {
  ...NAV_ICONS,
  ...ACTION_ICONS,
  ...DOMAIN_ICONS,
};

export const ICON_GROUPS = [
  { id: 'nav', title: '?i?u h??ng & khung', icons: NAV_ICONS },
  { id: 'actions', title: 'H?nh ??ng & tr?ng th?i', icons: ACTION_ICONS },
  { id: 'domain', title: 'S?c kh?e & h?c t?p', icons: DOMAIN_ICONS },
];
