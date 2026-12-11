import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1534 PresenceIndicator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1534" } });
  await measure(app, "1534 PresenceIndicator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1534 PRESENCEINDICATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
