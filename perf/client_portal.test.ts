import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1481 ClientPortal: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1481" } });
  await measure(app, "1481 ClientPortal mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1481 CLIENTPORTAL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
