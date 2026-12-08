import { createRouter, createWebHistory, type RouteRecordRaw } from "vue-router";

const routes : RouteRecordRaw[] = [
  {
    path:"/",
    name:"home",
    component: () => import("@/views/Home.vue"),
  },
  {
    path:"/level",
    name:"level",
    component: ()=>import("@/views/GameView.vue"),
  },
  {
    path:"/settings",
    name:"settings",
    component:() =>import("@/views/SettingsView.vue"),
    redirect:{name:"Display Settings"},
    children:[
      {
        path:"displaySettings",
        name:"Display Settings",
        component:() => import("@/views/settings/DisplaySettings.vue")
      },
      {
        path:"gameSettings",
        name:"GameSettings",
        component:() => import("@/views/settings/GameSettings.vue")
      },
      {
        path:"textSettings",
        name:"TextSettings",
        component:() =>import("@/views/settings/TextSettings.vue")
      },
      {
        path:"audioSettings",
        name:"AudioSettings",
        component:() => import("@/views/settings/AudioSettings.vue")
      },
      {
        path:"confirmOption",
        name:"ConfirmOption",
        component:() => import("@/views/settings/ConfirmOption.vue")
      }
    ]
  }
]

const router = createRouter({
  history : createWebHistory(import.meta.env.BASE_URL),
  routes
})

export default router;