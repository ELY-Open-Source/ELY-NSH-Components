import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0890 GenomicVariantTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0890" } });
  await measure(app, "0890 GenomicVariantTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0890 GENOMICVARIANTTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
