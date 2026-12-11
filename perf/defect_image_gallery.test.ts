import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2252 DefectImageGallery: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2252" } });
  await measure(app, "2252 DefectImageGallery mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2252 DEFECTIMAGEGALLERY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
