<script lang="ts" setup>
import { getKV } from "@/utils/kvStore";
import { ref, computed, onMounted } from "vue";

const isDisplay = ref<boolean>(true);
const name = ref<string>("Name");
const lastName = ref<string>("Last");
const characterExpressions = ref<string>("");
const text = ref<string>("Text dialogue");

const displayVar = computed(() => (isDisplay.value ? "flex" : "none"));

onMounted(() => {
  characterExpressions.value = getKV("logo").value!;
});

</script>
<template>
  <div
    class="CTContent"
    :style="{
      '--display': displayVar,
    }"
  >
    <div class="chacarter">
      <img :src="characterExpressions" class="characterExpressions" />
    </div>
    <div class="content">
      <div class="names">
        [<div class="name">{{ name }}</div>
        <div class="lastName">{{ lastName }}</div>]
      </div>
      <hr />
      <div class="text">{{ text }}</div>
    </div>
  </div>
</template>
<style lang="scss" scoped>
.CTContent {
  height: 100%;
  display: var(--display);
  opacity: var(--opacity);
  background-color: rgba(26, 128, 94, 0.206);
  display: flex;
  gap: 0.5rem;
  padding: 1rem;
}

.chacarter {
  height: 100%;
}

.characterExpressions {
  height: 80%;
}

.content{
  width: 100%;
  .names {
    display: flex;
    gap: 0.5rem;
  }
}
</style>
