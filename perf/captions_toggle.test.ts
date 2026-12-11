import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1983 CaptionsToggle: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1983" } });
  await measure(app, "1983 CaptionsToggle mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1983 CAPTIONSTOGGLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
