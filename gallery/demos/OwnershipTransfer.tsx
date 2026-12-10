import { View } from "nsh";
import { OwnershipTransfer } from "ely/saas";
import { sample } from "../samples/saas";

/** 1101 OwnershipTransfer: handing a workspace to a new owner: the person chosen, a warning of what changes, the workspace's name typed to confirm, and a key held to transfer. */
export function Demo() {
  return (
    <View class="gap-6">
      <OwnershipTransfer workspace={sample.workspaces[0]} people={sample.people} />
      <OwnershipTransfer workspace={sample.workspaces[1]} people={sample.people} variant="emergency" />
    </View>
  );
}
