import { View } from "nsh";
import { ApprovalStatus } from "ely/video";

/** 1469 ApprovalStatus: where the cut stands: the approval stages with the current one, and keys to approve or ask for changes. */
export function Demo() {
  return (
    <View class="gap-6">
      <ApprovalStatus stage={1} />
      <ApprovalStatus stage={3} variant="numbered" />
    </View>
  );
}
