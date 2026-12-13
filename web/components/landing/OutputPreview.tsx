import {
  JsonReportPreview,
  MarkdownReportPreview,
} from "@/components/landing/ReportPreviews";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/components/ui/tabs";

export function OutputPreview() {
  return (
    <div className="min-w-0 space-y-4">
      <Tabs defaultValue="markdown" className="min-w-0">
        <TabsList className="max-w-full overflow-x-auto">
          <TabsTrigger value="markdown" className="font-mono text-xs">
            --format markdown
          </TabsTrigger>
          <TabsTrigger value="json" className="font-mono text-xs">
            --format json
          </TabsTrigger>
        </TabsList>
        <TabsContent value="markdown" className="mt-4 min-w-0">
          <MarkdownReportPreview />
        </TabsContent>
        <TabsContent value="json" className="mt-4 min-w-0">
          <JsonReportPreview />
        </TabsContent>
      </Tabs>


    </div>
  );
}
