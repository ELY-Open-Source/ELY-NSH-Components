import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1734 MatchingAnimation: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1734" } });
  await measure(app, "1734 MatchingAnimation mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1734 MATCHINGANIMATION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
