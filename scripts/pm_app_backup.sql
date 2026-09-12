-- scripts/pm_app_backup.sql
--
-- PostgreSQL database dump
--

\restrict Ea6TKB78oFPPGHYwALVTFRPa06jxEnX8xdXxv8cGuAxSzYQOVJ8hJSWTQqazeDV

-- Dumped from database version 16.15
-- Dumped by pg_dump version 16.15

SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

SET default_tablespace = '';

SET default_table_access_method = heap;

--
-- Name: _sqlx_migrations; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public._sqlx_migrations (
    version bigint NOT NULL,
    description text NOT NULL,
    installed_on timestamp with time zone DEFAULT now() NOT NULL,
    success boolean NOT NULL,
    checksum bytea NOT NULL,
    execution_time bigint NOT NULL
);


--
-- Name: projects; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.projects (
    id uuid NOT NULL,
    name text NOT NULL,
    description text,
    status text DEFAULT 'planning'::text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL
);


--
-- Name: tasks; Type: TABLE; Schema: public; Owner: -
--

CREATE TABLE public.tasks (
    id uuid NOT NULL,
    project_id uuid NOT NULL,
    title text NOT NULL,
    description text,
    status text DEFAULT 'todo'::text NOT NULL,
    priority text DEFAULT 'medium'::text NOT NULL,
    created_at timestamp with time zone DEFAULT now() NOT NULL,
    updated_at timestamp with time zone DEFAULT now() NOT NULL,
    time_limit_hours integer
);


--
-- Data for Name: _sqlx_migrations; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public._sqlx_migrations (version, description, installed_on, success, checksum, execution_time) FROM stdin;
1	init	2026-09-03 04:28:45.957231+00	t	\\x6edae74326709f8b06e4e8cf165abd6dc2c6b0a777fb3cbc66166fec72f3bd680891c0f456a1ff2c9ad0775c640db619	7955291
2	add task time limit	2026-09-03 04:28:45.966455+00	t	\\x37bbb78082ecc6b8d604b061705f5461c5ef5a4110646a6af069252cfa28af04b96133e4096c42ca5f57f3e4908e670b	1104709
\.


--
-- Data for Name: projects; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.projects (id, name, description, status, created_at, updated_at) FROM stdin;
d8cf8ccd-2095-4ab3-90a2-16dee95375ce	Jimcast	Raycast / macos spotlight for developer	planning	2026-09-03 04:29:19.073023+00	2026-09-03 04:29:19.073023+00
157cef08-cce6-4771-a241-0480cdfe1888	Nixos-config	Nixos-config setup for both macos and linux nixos	planning	2026-09-03 04:30:31.164112+00	2026-09-03 04:30:31.164112+00
f3776345-47fb-45db-9d46-11e89aabc290	Jim-external	External apps for Jimcast.	planning	2026-09-04 16:52:34.100933+00	2026-09-04 16:52:34.100933+00
\.


--
-- Data for Name: tasks; Type: TABLE DATA; Schema: public; Owner: -
--

COPY public.tasks (id, project_id, title, description, status, priority, created_at, updated_at, time_limit_hours) FROM stdin;
27dde773-8aeb-48b1-b83d-a50362a0a22f	d8cf8ccd-2095-4ab3-90a2-16dee95375ce	CORE - AI ASSISTANCE Quiz.	[AI ASSISTANCE] Quiz need solve quiz to let ASSISTANCE continue working as an agent.	todo	medium	2026-09-04 16:18:18.849718+00	2026-09-04 17:33:25.336373+00	3
cb7e1b72-87ef-42aa-891b-31c68eecef74	f3776345-47fb-45db-9d46-11e89aabc290	JIM-TERM - Add Task Load count.	Add System that can count daily task that tell "today task is full, move to other day"	todo	low	2026-09-04 18:12:55.512489+00	2026-09-05 08:31:57.673773+00	24
a680d136-83d7-4ca1-9f0f-aed5ec286ebe	157cef08-cce6-4771-a241-0480cdfe1888	NVIM & TMUX - Add Key navigation.	Add keybinding to easily navigate and full height both tmux window vertical (project at top and command-line at bottom).	todo	medium	2026-09-04 17:44:23.821889+00	2026-09-04 17:46:17.355126+00	2
e725fde2-1c1e-44f5-b38b-3bd9e934144a	f3776345-47fb-45db-9d46-11e89aabc290	TERM-PM - add start & end date.	Add start & end date using date picker in ratatui.	todo	high	2026-09-04 16:54:25.729289+00	2026-09-04 17:48:27.610989+00	2
8fb98136-3a02-48a9-8449-976df1a8cb1e	157cef08-cce6-4771-a241-0480cdfe1888	Karabiner - add "tap once then hold"	Karabiner add action key tap once then hold "asdfjkl;" to perform [shift, control, option, command]	todo	low	2026-09-04 16:13:59.453803+00	2026-09-04 16:19:37.831722+00	2
ff767285-50bc-4b31-a3d8-041c26713521	f3776345-47fb-45db-9d46-11e89aabc290	JIM-TERM - Add Search Task.	\N	todo	high	2026-09-04 17:48:51.304863+00	2026-09-04 17:48:51.304863+00	2
5fb764ea-a62a-4c99-adc7-4fceb13cf45b	157cef08-cce6-4771-a241-0480cdfe1888	GHOSTTY - backgound & comment(#..) color.	Backgound and Comment(#...) color almost the same, change comment color to be lighter.	todo	medium	2026-09-04 18:01:08.168714+00	2026-09-04 18:01:08.168714+00	2
d0edd2a2-1c2b-4f0a-99e8-6d8dfb91858d	f3776345-47fb-45db-9d46-11e89aabc290	JIM-TERM - Bug, input stop follow cursor.	Focus not following cursor at the edge of input field, just make it go to next line.	todo	high	2026-09-04 18:02:58.861801+00	2026-09-04 18:02:58.861801+00	2
e5acf981-f8ac-46f5-bf4c-ad14dfbdf05d	157cef08-cce6-4771-a241-0480cdfe1888	Sketchybar & Aerospace - Add buttons	Add selection buttons if there are one app with multiple window inside aerospace workspace.	todo	high	2026-09-04 16:37:39.883037+00	2026-09-04 16:37:39.883037+00	2
85c4015f-17dc-40ba-87b0-ac4c43a1e59e	157cef08-cce6-4771-a241-0480cdfe1888	AEROSPACE - bug, initial window position.	Bug initial window position always at the bottom right corner when first showup.	todo	low	2026-09-04 16:49:29.288459+00	2026-09-04 16:49:29.288459+00	2
bbc16eb9-0aee-4948-b713-6992de4196a0	d8cf8ccd-2095-4ab3-90a2-16dee95375ce	CORE - Top 5 History search Section.	\N	todo	medium	2026-09-04 16:51:27.829412+00	2026-09-04 18:06:58.982252+00	2
d523f686-92ff-4deb-bd0f-d6f2effe3c84	d8cf8ccd-2095-4ab3-90a2-16dee95375ce	CORE - Add Delay input when filter.	Add Delay input when filtered one item and auto open expandable, it need to delay.	in_progress	high	2026-09-04 18:06:44.158309+00	2026-09-04 18:07:00.577489+00	2
de75e1e3-2120-4394-ba97-467fb7dc5437	d8cf8ccd-2095-4ab3-90a2-16dee95375ce	CORE - Filetering rows still now works very well.	Filetering rows still now works very well, nav already filtered but still show that shouldn't.	todo	high	2026-09-04 18:08:02.544113+00	2026-09-04 18:08:13.69867+00	2
8c636acc-b3aa-4c5d-a56f-818c76111b9a	d8cf8ccd-2095-4ab3-90a2-16dee95375ce	CORE - add item widget component.	Add item widget component. border, backgound, sytle(size, color, etc) in internal and external widget.j	todo	high	2026-09-04 18:18:10.891328+00	2026-09-04 18:18:10.891328+00	4
b371dea0-3495-4c98-b603-96311a75c165	157cef08-cce6-4771-a241-0480cdfe1888	Tmux - Add prefix for navigation.	Add prefix for navigation using '[' and ']' to find previous and next tag.	done	medium	2026-09-05 08:21:45.78393+00	2026-09-05 08:21:52.241826+00	2
\.


--
-- Name: _sqlx_migrations _sqlx_migrations_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public._sqlx_migrations
    ADD CONSTRAINT _sqlx_migrations_pkey PRIMARY KEY (version);


--
-- Name: projects projects_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.projects
    ADD CONSTRAINT projects_pkey PRIMARY KEY (id);


--
-- Name: tasks tasks_pkey; Type: CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.tasks
    ADD CONSTRAINT tasks_pkey PRIMARY KEY (id);


--
-- Name: idx_tasks_project_id; Type: INDEX; Schema: public; Owner: -
--

CREATE INDEX idx_tasks_project_id ON public.tasks USING btree (project_id);


--
-- Name: tasks tasks_project_id_fkey; Type: FK CONSTRAINT; Schema: public; Owner: -
--

ALTER TABLE ONLY public.tasks
    ADD CONSTRAINT tasks_project_id_fkey FOREIGN KEY (project_id) REFERENCES public.projects(id) ON DELETE CASCADE;


--
-- PostgreSQL database dump complete
--

\unrestrict Ea6TKB78oFPPGHYwALVTFRPa06jxEnX8xdXxv8cGuAxSzYQOVJ8hJSWTQqazeDV

