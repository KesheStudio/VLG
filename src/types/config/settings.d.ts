interface AudioConfigItem {
  isPlay:boolean;
  volume:number
  isFadePlay?:boolean;
  fadeTime?:number;
}

interface AudioConfig {
  music:AudioConfigItem;
  dialogue:AudioConfigItem;
  sfx:AudioConfigItem
}

interface TextConfig {
  isAuto:boolean
}

export interface Settings {
  audio:AudioConfig
  text:TextConfig
}