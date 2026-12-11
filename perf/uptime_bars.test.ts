import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1212 UptimeBars: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1212" } });
  await measure(app, "1212 UptimeBars mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1212 UPTIMEBARS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
