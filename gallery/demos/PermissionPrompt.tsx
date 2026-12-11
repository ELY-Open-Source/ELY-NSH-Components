import { View } from "nsh";
import { PermissionPrompt } from "ely/ai";
import { sample } from "../samples/ai";

/** 2553 PermissionPrompt: a tool asking for access: which tool and what it may reach, the choice to allow once, always or deny, and a key to answer. */
export function Demo() {
  return (
    <View class="gap-6">
      <PermissionPrompt tool={sample.perm_tool} scope={sample.perm_scope} />
      <PermissionPrompt tool={sample.perm_tool_2} scope={sample.perm_scope_2} variant="card" />
    </View>
  );
}
