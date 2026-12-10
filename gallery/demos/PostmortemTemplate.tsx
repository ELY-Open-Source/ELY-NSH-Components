import { View } from "nsh";
import { PostmortemTemplate } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1210 PostmortemTemplate: writing up an incident: the sections to cover as steps, the write-up in Markdown, the follow-up actions as a list to fill, and a key to publish. */
export function Demo() {
  return (
    <View class="gap-6">
      <PostmortemTemplate value={sample.postmortem} actions={sample.followups} />
      <PostmortemTemplate value={sample.postmortem} actions={sample.followups} variant="tabs" />
    </View>
  );
}
