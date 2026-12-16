-- Prevent duplicate alert records when event ingestion is retried.
with duplicate_alerts as (
  select id,
         row_number() over (
           partition by event_id, rule_id
           order by created_at, id
         ) as duplicate_number
  from alerts
  where event_id is not null
)
delete from alerts a
using duplicate_alerts d
where a.id = d.id
  and d.duplicate_number > 1;

create unique index if not exists alerts_event_rule_unique_idx
  on alerts (event_id, rule_id)
  where event_id is not null;
