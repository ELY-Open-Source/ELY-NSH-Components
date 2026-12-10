import { View } from "nsh";
import { FollowersList } from "ely/social";
import { sample } from "../samples/social";

/** 1896 FollowersList: the people who follow you: a search line, then each follower's avatar, name and handle with a follow-back or remove key. */
export function Demo() {
  return (
    <View class="gap-6">
      <FollowersList names={sample.people} handles={sample.handles} following={[0, 2]} />
      <FollowersList names={sample.people} handles={sample.handles} following={[]} variant="square" />
    </View>
  );
}
