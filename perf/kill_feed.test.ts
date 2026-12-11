import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2085 KillFeed: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2085" } });
  await measure(app, "2085 KillFeed mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2085 KILLFEED");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
