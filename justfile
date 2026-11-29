set dotenv-load

dj := "docker compose -f dev/domjudge/compose.yaml"
console := dj + " exec -T -u www-data domserver /opt/domjudge/domserver/webapp/bin/console"
secrets := "/opt/domjudge/domserver/etc"

# List recipes
default:
    @just --list

# Start the local DOMjudge (web UI and API on http://localhost:12345)
dj-up:
    {{dj}} up -d mariadb domserver
    @echo "waiting for domserver..."
    @until {{dj}} exec -T domserver test -f {{secrets}}/restapi.secret 2>/dev/null \
        && curl -sf -o /dev/null http://localhost:12345/api/v4/info; do sleep 3; done
    @# A recreated domserver container generates new secrets, but the database
    @# keeps the old passwords: bring them back in line.
    @judgehost=$({{dj}} exec -T domserver awk '!/^#/ && NF {print $NF}' {{secrets}}/restapi.secret) \
        && {{console}} -q domjudge:reset-user-password judgehost "$judgehost" \
        && printf 'JUDGEDAEMON_PASSWORD=%s\n' "$judgehost" > dev/domjudge/.env
    @{{console}} -q domjudge:reset-user-password admin "$(just _admin-password)"
    {{dj}} --profile judge up -d judgehost
    @just dj-admin

# Print the local DOMjudge admin password
dj-admin:
    @echo "admin password: $(just _admin-password)"

# DJ_PASSWORD from .env if set, else the one DOMjudge generated
_admin-password:
    @if [ -n "${DJ_PASSWORD:-}" ]; then printf '%s\n' "$DJ_PASSWORD" | sed 's/[[:space:]]*$//'; \
        else {{dj}} exec -T domserver cat {{secrets}}/initial_admin_password.secret; fi

# Submit a correct solution to the demo contest (problems: hello, fltcmp, boolfind)
dj-solve problem team="exteam":
    #!/usr/bin/env sh
    set -eu
    dir=/opt/domjudge/domserver/example_problems/{{problem}}/submissions/accepted
    file=$({{dj}} exec -T domserver sh -c "ls $dir/*.c | head -1")
    tmp=$(mktemp -d)
    {{dj}} exec -T domserver cat "$file" > "$tmp/solution.c"
    pass=$(just _admin-password)
    if ! out=$(curl -s --fail-with-body -u "admin:$pass" -X POST http://localhost:12345/api/v4/contests/demo/submissions \
        -F problem_id={{problem}} -F language_id=c -F team_id={{team}} \
        -F "code[]=@$tmp/solution.c;filename=solution.c"); then
        rm -r "$tmp"
        echo "submission rejected: $out" >&2
        exit 1
    fi
    rm -r "$tmp"
    echo "submitted {{problem}} for {{team}}; judging takes a few seconds"

# Restart the demo contest from now, without submissions or balloons
dj-restart:
    @{{dj}} exec -T mariadb mariadb -udomjudge -pdomjudge domjudge -e " \
        SET FOREIGN_KEY_CHECKS = 0; \
        DELETE FROM balloon; \
        DELETE FROM judging_run_output; \
        DELETE FROM judging_run; \
        DELETE FROM judging; \
        DELETE FROM judgetask; \
        DELETE FROM queuetask; \
        DELETE FROM submission_file; \
        DELETE FROM submission; \
        DELETE FROM scorecache; \
        DELETE FROM rankcache; \
        DELETE FROM event WHERE endpointtype IN ('submissions', 'judgements', 'runs'); \
        SET FOREIGN_KEY_CHECKS = 1; \
        SET time_zone = '+00:00'; \
        SET @start = UNIX_TIMESTAMP() - 60; \
        UPDATE contest SET \
            activatetime = @start, starttime = @start, \
            freezetime = @start + 4 * 3600, endtime = @start + 5 * 3600, \
            activatetime_string = FROM_UNIXTIME(@start, '%Y-%m-%d %H:%i:%s UTC'), \
            starttime_string = FROM_UNIXTIME(@start, '%Y-%m-%d %H:%i:%s UTC'), \
            freezetime_string = '+4:00:00', endtime_string = '+5:00:00' \
        WHERE externalid = 'demo';"
    @{{console}} -q domjudge:refresh-cache
    @echo "demo contest restarted: 5 hours from now, frozen after 4"

# Stop the local DOMjudge (keeps its database)
dj-down:
    {{dj}} --profile judge down

# Stop the local DOMjudge and delete its database
dj-reset:
    {{dj}} --profile judge down -v
    rm -f dev/domjudge/.env
