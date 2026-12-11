import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1763 WalkingSegment: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1763" } });
  await measure(app, "1763 WalkingSegment mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1763 WALKINGSEGMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
