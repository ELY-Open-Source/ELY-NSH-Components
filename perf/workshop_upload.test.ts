import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2184 WorkshopUpload: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2184" } });
  await measure(app, "2184 WorkshopUpload mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2184 WORKSHOPUPLOAD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
