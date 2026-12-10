import { View } from "nsh";
import { TaskFromComment } from "ely/video";
import { sample } from "../samples/video";

/** 1473 TaskFromComment: turning a comment into a task: the comment, who does it, when it is due, and a key to make the task. */
export function Demo() {
  return (
    <View class="gap-6">
      <TaskFromComment author="Ana Ruiz" comment="Swap the music at 1:12." people={sample.reviewers} due="2026-12-14" />
      <TaskFromComment author="Leo Brandt" comment="Grade the dusk shots warmer." people={sample.reviewers} due="2026-12-18" variant="rail" />
    </View>
  );
}
