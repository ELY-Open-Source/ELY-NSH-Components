import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2245 InspectionForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2245" } });
  await measure(app, "2245 InspectionForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2245 INSPECTIONFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
