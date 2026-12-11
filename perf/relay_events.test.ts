import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2312 RelayEvents: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2312" } });
  await measure(app, "2312 RelayEvents mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2312 RELAYEVENTS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
