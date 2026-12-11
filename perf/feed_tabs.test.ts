import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1877 FeedTabs: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1877" } });
  await measure(app, "1877 FeedTabs mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1877 FEEDTABS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
