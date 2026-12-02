'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { cx } from '@/components/ui';
import { useCan, useMe } from '@/lib/me-context';
import { visibleAutomationTabs } from './tabs';
import { useOwnsTriggers } from './use-owns-triggers';

/**
 * The tabs of « Automatisations », as links: each its own address, the
 * current one marked for assistive technologies; on a phone they scroll
 * sideways rather than wrap.
 */
export function AutomationTabs() {
  const me = useMe();
  const pathname = usePathname();
  const ownsTriggers = useOwnsTriggers(useCan('hook:manage'));
  return (
    <nav aria-label="Automatisations" className="mb-6 overflow-x-auto border-b border-line">
      <ul className="flex min-w-max gap-1">
        {visibleAutomationTabs({ me, ownsTriggers }).map((tab) => {
          const active = pathname === tab.href || pathname.startsWith(`${tab.href}/`);
          return (
            <li key={tab.href}>
              <Link
                href={tab.href}
                aria-current={active ? 'page' : undefined}
                className={cx(
                  '-mb-px block border-b-2 px-3 py-2 text-sm transition',
                  active
                    ? 'border-accent font-medium text-accent'
                    : 'border-transparent text-muted hover:text-fg',
                )}
              >
                {tab.label}
              </Link>
            </li>
          );
        })}
      </ul>
    </nav>
  );
}
