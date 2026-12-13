import type { Vendor } from '@/api/java';
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';

import { vendorLabel } from './labels';
import { useJavaVendor, useSetJavaVendor } from './queries';

const VENDORS: Vendor[] = ['mojang', 'adoptium', 'zulu'];

export function VendorSelect({ id }: { id: string }) {
  const vendor = useJavaVendor().data;
  const setVendor = useSetJavaVendor();
  const items = VENDORS.map((value) => ({
    value,
    label: vendorLabel[value](),
  }));

  return (
    <Select
      items={items}
      value={vendor ?? null}
      disabled={vendor === undefined || setVendor.isPending}
      onValueChange={(value) => {
        if (value) setVendor.mutate(value);
      }}
    >
      <SelectTrigger id={id} className="w-48">
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectGroup>
          {items.map((item) => (
            <SelectItem key={item.value} value={item.value}>
              {item.label}
            </SelectItem>
          ))}
        </SelectGroup>
      </SelectContent>
    </Select>
  );
}
