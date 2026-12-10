import { View } from "nsh";
import { BranchSelector } from "ely/devtools";
import { sample } from "../samples/devtools";

/** 1165 BranchSelector: the branch or tag in view: a key naming it that opens a pane with a switch between branches and tags, a find box over them, and a key to create a branch from what was typed. */
export function Demo() {
  return (
    <View class="gap-6">
      <BranchSelector branches={sample.branches} tags={sample.release_tags} current="main" />
      <BranchSelector branches={sample.branches} tags={sample.release_tags} current="main" variant="ink" />
    </View>
  );
}
