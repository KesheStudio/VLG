export interface LanguageOption {
  /** 语言标识，同时是 `text/<value>/` 目录名 */
  value: string;
  /** 下拉菜单中显示的语言名 */
  label: string;
}

export interface LanguageConfig {
  items: LanguageOption[];
}
