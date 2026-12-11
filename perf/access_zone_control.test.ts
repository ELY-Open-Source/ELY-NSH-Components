import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2278 AccessZoneControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2278" } });
  await measure(app, "2278 AccessZoneControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2278 ACCESSZONECONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
