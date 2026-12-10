import { View } from "nsh";
import { BackupRestore } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1233 BackupRestore: backups of a database: the schedule and a key to back up now, the backups on a rail with when and how big, and a confirm before restoring the chosen one. */
export function Demo() {
  return (
    <View class="gap-6">
      <BackupRestore names={sample.backups} times={sample.backup_times} sizes={sample.backup_sizes} schedule={sample.backup_schedule} />
      <BackupRestore names={sample.backups} times={sample.backup_times} sizes={sample.backup_sizes} schedule={sample.backup_schedule} variant="ledger" />
    </View>
  );
}
