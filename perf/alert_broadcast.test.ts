import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2456 AlertBroadcast: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2456" } });
  await measure(app, "2456 AlertBroadcast mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2456 ALERTBROADCAST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
