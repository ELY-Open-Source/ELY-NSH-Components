import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0141 DataTable: flings through 100,000 rows and sorts", async () => {
  const app = await open("../App.tsx", { storage: { page: "0141" } });
  await app.press("0141 DATATABLE");
  await app.waitFor("role:list[ORDER TABLE] >> nth=0");
  await measure(app, "0141 DataTable scroll 100k", async () => {
    for (let i = 0; i < 3; i++) {
      await app.scroll("role:list[ORDER TABLE] >> nth=0", 4000);
    }
    await app.press("QTY >> nth=0");
    for (let i = 0; i < 3; i++) {
      await app.scroll("role:list[ORDER TABLE] >> nth=0", -4000);
    }
  });
}, 180_000);
