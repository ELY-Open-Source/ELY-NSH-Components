import { View } from "nsh";
import { LessonPlayer } from "ely/education";
import { sample } from "../samples/education";

/** 0934 LessonPlayer: a video lesson: the player with its captions, a speed control under it, the transcript that follows the playhead, and a key that marks the lesson done. */
export function Demo() {
  return (
    <View class="gap-6">
      <LessonPlayer src={sample.stream} title={sample.lessons[0]} cues={sample.lesson_cues} times={sample.lesson_times} />
      <LessonPlayer src={sample.stream} title={sample.lessons[1]} cues={sample.lesson_cues} times={sample.lesson_times} variant="theater" />
    </View>
  );
}
