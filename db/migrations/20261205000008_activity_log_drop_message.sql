-- Activity log: the plain-language `message` is no longer wanted; `action` + details remain.
alter table activity_log drop column message;
