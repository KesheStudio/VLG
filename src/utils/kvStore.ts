import { computed, type ComputedRef } from "vue"
import { storeToRefs } from "pinia";
import { useKVStore } from "@/stores/kv";


export function getKV<T = string>(k: string): ComputedRef<T | undefined> {
  const kv = useKVStore();
  const { map } = storeToRefs(kv);
  return computed(() => map.value[k] as T | undefined);
}