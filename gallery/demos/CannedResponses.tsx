import { View } from "nsh";
import { CannedResponses } from "ely/saas";
import { sample } from "../samples/saas";

/** 1148 CannedResponses: saved replies an agent drops into a ticket: the replies by folder, a search, the chosen reply's text, and a key to insert it. */
export function Demo() {
  return (
    <View class="gap-6">
      <CannedResponses folders={sample.reply_folders} titles={sample.reply_titles} members={sample.reply_members} bodies={sample.reply_bodies} />
      <CannedResponses folders={sample.reply_folders} titles={sample.reply_titles} members={sample.reply_members} bodies={sample.reply_bodies} variant="quiet" />
    </View>
  );
}
