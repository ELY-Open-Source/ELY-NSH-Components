import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2523 OpenDataPortal: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2523" } });
  await measure(app, "2523 OpenDataPortal mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2523 OPENDATAPORTAL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
