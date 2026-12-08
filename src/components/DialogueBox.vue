<script lang="ts" setup>
import { getKV } from "@/utils/kvStore";
import { ref, computed, onMounted } from "vue";

const isDisplay = ref<boolean>(true);
const name = ref<string>("Name");
const lastName = ref<string>("Last");
const characterExpressions = ref<string>("");
const logo = ref<string>("")
const text = ref<string>("Text dialogue");

const displayVar = computed(() => (isDisplay.value ? "flex" : "none"));

onMounted(() => {
  if (getKV("logo")){
    characterExpressions.value = getKV("logo").value!;
  } else {
    characterExpressions.value = ""
  }
  
  logo.value = getKV("logo").value!;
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
      <div class="r">
        <img :src="characterExpressions" class="characterExpressions">
        <img :src="logo" class="logo" />
      </div>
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
  width: 15%;

  .r{
    position: relative;
    height: 100%;
    width: 100%;
    > *{
      height: 80%;
      position: absolute;
      top: 0;
      left: 0;
    }
    .characterExpressions {
      z-index: 50;
    }
    
    .logo {
      height: 80%;
    }
  }
}

.content{
  width: 100%;
  .names {
    display: flex;
    gap: 0.5rem;
  }
}
</style>
