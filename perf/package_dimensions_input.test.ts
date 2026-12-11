import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0718 PackageDimensionsInput: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0718" } });
  await measure(app, "0718 PackageDimensionsInput mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0718 PACKAGEDIMENSIONSINPUT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
