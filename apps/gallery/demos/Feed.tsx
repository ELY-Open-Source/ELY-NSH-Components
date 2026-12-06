import { signal, View } from "nsh";
import { Feed } from "ely-nsh";

const authors = ["Mara", "Tomas", "Ines", "Jonas"];
const bodies = [
  "Recorded take 3 of the kick, tight on the grid.",
  "Cut the bass below 40 Hz to clear the main out.",
  "Bounced the snare with the room mic blended in.",
  "Lead synth is comped from takes 2 and 5.",
  "Panned the hats 30 percent left.",
  "Printed stems for the mastering pass.",
];
const post = (i: number) => ({ author: authors[i % authors.length], time: `${String(11 - Math.floor(i / 2)).padStart(2, "0")}:${i % 2 ? "15" : "40"}`, body: bodies[i % bodies.length] });

export default function FeedDemo() {
  const posts = signal([0, 1, 2].map(post));
  return (
    <View class="h-[480px] w-[480px] max-w-full">
      <Feed label="Activity" posts={posts()} total={bodies.length}
        onLoadMore={() => posts.set([...posts(), ...[0, 1, 2].map((k) => post(posts().length + k)).slice(0, bodies.length - posts().length)])} />
    </View>
  );
}
