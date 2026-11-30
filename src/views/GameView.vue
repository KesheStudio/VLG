<script lang="ts" setup>
import DialogueBox from '@/components/DialogueBox.vue';
import { getKV } from '@/utils/kvStore';
import { ref } from 'vue';

const main = ref<string>(getKV<string>("mainBackgroundImageUrl").value!)


</script>
<template>
  <div class="TContent">
    <div class="back">
      <img :src="main">
    </div>
    <div class="character">

    </div>
    <div class="dialogue">
      <DialogueBox />
    </div>
    <div class="menu">
      
    </div>
  </div>
</template>

<style lang="scss" scoped>
.TContent{
  position: relative;
  height: 100%;
}

.back{
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  background-color: red;
  > img{
      height: 100%;
      top: 0;
      left: 0;
      z-index: -1;
  }
}

.dialogue{
  position: absolute;
  z-index: 15;
  left: 0;
  right: 0;
  bottom: 0;
  height: 30%;
}

.menu{
  z-index: 16;
  position: absolute;
  right: 0;
  bottom: 0;
  color: #00ffff;
}

</style>