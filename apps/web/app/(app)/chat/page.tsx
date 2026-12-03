import { ChatView } from '@/components/chat/chat-view';

export default async function ChatHome({
  searchParams,
}: {
  searchParams: Promise<{ archived?: string | string[] }>;
}) {
  // The archived conversations listed (ADR-239).
  const { archived } = await searchParams;
  return <ChatView conversationId={null} archived={archived === '1'} />;
}
