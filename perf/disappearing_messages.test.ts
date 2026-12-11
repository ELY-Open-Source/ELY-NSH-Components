import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1940 DisappearingMessages: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1940" } });
  await measure(app, "1940 DisappearingMessages mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1940 DISAPPEARINGMESSAGES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
