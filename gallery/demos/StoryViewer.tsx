import { signal, View } from "nsh";
import { StoryViewer } from "ely/social";
import { Button } from "ely/ui";
import { sample } from "../samples/social";

/** 1873 StoryViewer: a story over the whole screen: lamps for each frame across the top, the author and time, the frame, back and next keys, and a reply line. */
export function Demo() {
  const open = signal(false);
  return (<View class="gap-4"><Button label={sample.story_open} onPress={() => open.set(true)} /> <StoryViewer open={open()} author={sample.people[0]} images={sample.photos} times={sample.story_times} onClose={() => open.set(false)} /></View>);
}
