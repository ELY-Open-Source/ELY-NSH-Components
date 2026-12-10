import { View } from "nsh";
import { ClientPortal } from "ely/video";
import { sample } from "../samples/video";

/** 1481 ClientPortal: the client's own page: their projects as cards with the latest state, and the news from the team. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClientPortal client="Northline TV" projects={sample.projects} states={sample.project_states} authors={sample.comment_authors} updates={sample.updates} times={sample.update_times} />
      <ClientPortal client="Streamhouse" projects={sample.projects} states={sample.project_states} authors={sample.comment_authors} updates={sample.updates} times={sample.update_times} variant="cards" />
    </View>
  );
}
