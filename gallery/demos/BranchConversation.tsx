import { View } from "nsh";
import { BranchConversation } from "ely/ai";
import { sample } from "../samples/ai";

/** 2545 BranchConversation: branches of a reply: your prompt, the reply on the branch shown with which branch of how many, dots to move between them, and a key to start a branch. */
export function Demo() {
  return (
    <View class="gap-6">
      <BranchConversation prompt={sample.branch_prompt} branches={sample.branch_replies} value={1} author={sample.agent_name} />
      <BranchConversation prompt={sample.branch_prompt} branches={sample.branch_replies} value={0} author={sample.agent_name} variant="bars" />
    </View>
  );
}
