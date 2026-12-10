import { View } from "nsh";
import { CommitList } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1163 CommitList: a branch's history, newest first: a find field over messages and authors, the commits on a rail with author and hash under each, and a key for older ones. */
export function Demo() {
  return (
    <View class="gap-6">
      <CommitList messages={sample.commit_messages} authors={sample.commit_authors} hashes={sample.commit_hashes} times={sample.commit_times} />
      <CommitList messages={sample.commit_messages} authors={sample.commit_authors} hashes={sample.commit_hashes} times={sample.commit_times} variant="ledger" />
    </View>
  );
}
