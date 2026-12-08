import { AudioPlayer } from "./audioPlayer";

interface Dialogue {
  voice: string | null;
  text: string;
}

export class Typewriter {
  public queue: Dialogue[] = [];

  constructor(queue: Dialogue[]) {
    this.queue = queue;

    const batch: string[] = this.queue
      .map(({ voice }) => voice)
      .filter((v): v is string => !!v?.trim());

    AudioPlayer.dialogue.queue.addMany(batch);
    AudioPlayer.dialogue.queue.loadAll();
  }

  public play(key:string){
    console.log(key)
  }
}
