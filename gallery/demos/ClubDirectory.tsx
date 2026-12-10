import { View } from "nsh";
import { ClubDirectory } from "ely/education";
import { sample } from "../samples/education";

/** 1023 ClubDirectory: clubs to join: a switch between club kinds, the clubs of that kind with when they meet, and the one chosen with its members, a line about it and a key to join or leave. */
export function Demo() {
  return (
    <View class="gap-6">
      <ClubDirectory clubs={sample.clubs} kinds={sample.club_kinds} meets={sample.club_meets} blurbs={sample.club_blurbs} members={sample.club_members} joined={[1]} />
      <ClubDirectory clubs={sample.clubs} kinds={sample.club_kinds} meets={sample.club_meets} blurbs={sample.club_blurbs} members={sample.club_members} joined={[]} variant="index" />
    </View>
  );
}
