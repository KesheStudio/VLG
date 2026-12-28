import ConfirmDialog from "@/components/ConfirmDialog.vue";
import { showDialog } from "@/utils/Dialog";
import { useSettingsStore } from "@/stores/settings";
import { useI18n } from "@/utils/i18n";
import type { ConfirmConfig } from "@/types/config/settings";

export interface ConfirmResult {
  confirmed: boolean;
  remember: boolean;
}

export interface ConfirmOptions {
  title?: string;
  detail?: string;
  confirmText?: string;
  cancelText?: string;
  rememberLabel?: string;
  showRemember?: boolean;
}

/**
 * 弹出二次确认框，并返回是否确认以及是否勾选了「下次不再提醒」。
 */
export async function confirmDialog(
  message: string,
  options: ConfirmOptions = {},
): Promise<ConfirmResult> {
  const container = document.querySelector<HTMLElement>(".TopBox");
  const result = await showDialog<ConfirmResult>(ConfirmDialog, {
    props: { message, ...options },
    closeEvents: ["ok", "cancel"],
    container: container ?? undefined,
  });
  return result ?? { confirmed: false, remember: false };
}

/**
 * 按确认选项中的开关决定是否弹出确认框。
 * 勾选「下次不再提醒」并确认后，会关闭对应操作在确认选项中的开关。
 */
export function useConfirm() {
  const store = useSettingsStore();
  const { t } = useI18n();

  const ask = async (
    action: keyof ConfirmConfig,
    message: string,
    detail?: string,
  ): Promise<boolean> => {
    if (!store.settings.confirm[action]) {
      return true;
    }

    const result = await confirmDialog(message, {
      title: t("确认操作"),
      detail,
      confirmText: t("确定"),
      cancelText: t("取消"),
      rememberLabel: t("下次不再提醒"),
    });

    if (result.confirmed && result.remember) {
      store.settings.confirm[action] = false;
    }

    return result.confirmed;
  };

  return { ask };
}
