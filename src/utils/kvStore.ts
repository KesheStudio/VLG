import { computed, type ComputedRef } from "vue"
import { storeToRefs } from "pinia";
import { useKVStore } from "@/stores/kv";


export function getKV<T = string>(k: string): ComputedRef<T | undefined> {
  const kv = useKVStore();
  const { map } = storeToRefs(kv);
  return computed(() => map.value[k] as T | undefined);
}

export function getKVMany<T = string>(keys: string[]): ComputedRef<Record<string, T | undefined>> {
  const kv = useKVStore();
  const { map } = storeToRefs(kv);
  return computed(() => {
    const result: Record<string, T | undefined> = {};
    for (const k of keys) {
      result[k] = map.value[k] as T | undefined;
    }
    return result;
  });
}

export function getKVKeys(): ComputedRef<string[]> {
  const kv = useKVStore();
  const { map } = storeToRefs(kv);
  return computed(() => Object.keys(map.value));
}

export function setKV<T = string>(k: string, v: T): void {
  const kv = useKVStore();
  kv.set(k, v);
}

export function setKVMany(entries: Record<string, unknown>): void {
  const kv = useKVStore();
  for (const [k, v] of Object.entries(entries)) {
    kv.set(k, v);
  }
}

export function removeKV(k: string): void {
  const kv = useKVStore();
  kv.remove(k);
}

export function clearKV(): void {
  const kv = useKVStore();
  kv.clear();
}

export function hasKV(k: string): ComputedRef<boolean> {
  const kv = useKVStore();
  const { map } = storeToRefs(kv);
  return computed(() => k in map.value);
}