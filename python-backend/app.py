from flask import Flask, jsonify
from flask_cors import CORS

from config import CORS_ORIGINS
from db import connect, ensure_schema
from routes import plaid_bp
from settings import settings_bp

def create_app() -> Flask:
    app = Flask(__name__)
    CORS(app, origins=CORS_ORIGINS)
    app.register_blueprint(plaid_bp)
    app.register_blueprint(settings_bp)

    @app.get("/health")
    def health():
        try:
            with connect() as conn:
                conn.execute("SELECT 1")
            return jsonify(status="ok", database="ok")
        except Exception:
            return jsonify(status="degraded", database="error"), 503

    return app


app = create_app()
ensure_schema()
