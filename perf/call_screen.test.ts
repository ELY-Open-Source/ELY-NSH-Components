import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1665 CallScreen: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1665" } });
  await measure(app, "1665 CallScreen mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1665 CALLSCREEN");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
