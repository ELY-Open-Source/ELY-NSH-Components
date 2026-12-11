import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2376 UsageByHour: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2376" } });
  await measure(app, "2376 UsageByHour mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2376 USAGEBYHOUR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
