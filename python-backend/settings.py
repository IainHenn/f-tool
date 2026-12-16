from flask import Blueprint, jsonify, request
import json

settings_bp = Blueprint("settings", __name__, url_prefix="/settings")

@settings_bp.get("/")
def get_settings():

    try:  
        settings_dict = {}

        try:
            with open("settings.json", "r") as settings_file:
                settings_dict = json.load(settings_file)

        except FileNotFoundError:
            return jsonify({"error": "Settings file not configured/found!"}), 404

        if not settings_dict:
            settings_dict = {
                "monthly_max": 500
            }

            with open("settings.json", "w", encoding="utf-8") as settings_file:
                json.dump(settings_dict, settings_file, indent=4)
        
        return jsonify({"settings": settings_dict}), 200

    except Exception as _:
        return jsonify({"error": "Internal server error"}), 500


@settings_bp.patch("/")
def update_settings():
    try:
        data = request.get_json(silent=True)

        if not data:
            return jsonify({"error": "No input body found."}), 400


        if data.get("monthly_max", None) is None:
            return jsonify({"error": "Invalid setting parameters being updated."}), 400


        settings_dict = {}

        with open("settings.json", "r") as settings_file:
            settings_dict = json.load(settings_file)

        settings_dict["monthly_max"] = data.get("monthly_max")

        with open("settings.json", "w", encoding="utf-8") as settings_file:
            json.dump(settings_dict, settings_file, indent=4)

        return jsonify({"settings": settings_dict}), 200
            
    except Exception as _:
        return jsonify({"error": "Internal server error"}), 500