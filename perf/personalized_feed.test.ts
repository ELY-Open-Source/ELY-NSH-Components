import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0624 PersonalizedFeed: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0624" } });
  await measure(app, "0624 PersonalizedFeed mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0624 PERSONALIZEDFEED");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
