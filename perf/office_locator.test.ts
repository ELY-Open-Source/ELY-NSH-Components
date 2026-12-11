import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2429 OfficeLocator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2429" } });
  await measure(app, "2429 OfficeLocator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2429 OFFICELOCATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
