import { ChatView } from '@/components/chat/chat-view';

export default async function ConversationPage({
  params,
  searchParams,
}: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ archived?: string | string[] }>;
}) {
  const { id } = await params;
  // The archived conversations listed, from one to the next (ADR-239).
  const { archived } = await searchParams;
  return <ChatView key={id} conversationId={id} archived={archived === '1'} />;
}
