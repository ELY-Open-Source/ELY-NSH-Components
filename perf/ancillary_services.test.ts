import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2348 AncillaryServices: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2348" } });
  await measure(app, "2348 AncillaryServices mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2348 ANCILLARYSERVICES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
