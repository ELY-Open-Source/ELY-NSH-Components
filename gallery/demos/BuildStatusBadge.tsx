import { View } from "nsh";
import { BuildStatusBadge } from "ely/devtools";

/** 1182 BuildStatusBadge: a build's state in a line: a lamp with the state word, the workflow and run number as a stamp, and a link to the run. */
export function Demo() {
  return (
    <View class="gap-6">
      <BuildStatusBadge workflow="ci" run={42} />
      <BuildStatusBadge workflow="ci" run={43} state={2} variant="ink" />
    </View>
  );
}
